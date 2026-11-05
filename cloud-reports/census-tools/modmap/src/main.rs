// Scratch census tool: walks the Loom crate's module tree from given roots,
// records modules (file and inline) with their cfg attributes, and every item
// with its extent, ident line, cfg/test attributes, and normalized body hashes.
use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use serde::Serialize;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use syn::spanned::Spanned;

#[derive(Serialize)]
struct Module {
    id: usize,
    path: String,
    file: String,
    inline: bool,
    via_path_attr: bool,
    parent: Option<usize>,
    decl_file: Option<String>,
    decl_line: Option<usize>,
    cfgs: Vec<String>,
    start_line: usize,
    end_line: usize,
    resolved: bool,
    parse_error: Option<String>,
}

#[derive(Serialize)]
struct Item {
    id: usize,
    module: usize,
    file: String,
    kind: String,
    name: String,
    ident_line: usize,
    start_line: usize,
    end_line: usize,
    cfgs: Vec<String>,
    is_test: bool,
    vis: String,
    parent_item: Option<usize>,
    self_ty: Option<String>,
    trait_: Option<String>,
    exact_hash: Option<String>,
    shape_hash: Option<String>,
    body_tokens: usize,
}

struct Walker {
    root: PathBuf,
    modules: Vec<Module>,
    items: Vec<Item>,
    seen_files: HashSet<PathBuf>,
    included: Vec<(String, String, usize, usize)>,
}

const KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
    "where", "while", "async", "await", "dyn", "Some", "None", "Ok", "Err", "Vec", "String",
    "Option", "Result", "Box", "usize", "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32",
    "i64", "i128", "isize", "bool", "str", "char", "f32", "f64",
];

fn flatten(ts: TokenStream, exact: &mut Vec<String>, shape: &mut Vec<String>) {
    for tt in ts {
        match tt {
            TokenTree::Group(g) => {
                let (o, c) = match g.delimiter() {
                    proc_macro2::Delimiter::Parenthesis => ("(", ")"),
                    proc_macro2::Delimiter::Brace => ("{", "}"),
                    proc_macro2::Delimiter::Bracket => ("[", "]"),
                    proc_macro2::Delimiter::None => ("", ""),
                };
                exact.push(o.to_string());
                shape.push(o.to_string());
                flatten(g.stream(), exact, shape);
                exact.push(c.to_string());
                shape.push(c.to_string());
            }
            TokenTree::Ident(i) => {
                let s = i.to_string();
                if KEYWORDS.contains(&s.as_str()) {
                    shape.push(s.clone());
                } else {
                    shape.push("$i".to_string());
                }
                exact.push(s);
            }
            TokenTree::Punct(p) => {
                exact.push(p.as_char().to_string());
                shape.push(p.as_char().to_string());
            }
            TokenTree::Literal(l) => {
                exact.push(l.to_string());
                shape.push("$l".to_string());
            }
        }
    }
}

fn hashes(ts: TokenStream) -> (String, String, usize) {
    let mut exact = Vec::new();
    let mut shape = Vec::new();
    flatten(ts, &mut exact, &mut shape);
    let mut h1 = DefaultHasher::new();
    exact.hash(&mut h1);
    let mut h2 = DefaultHasher::new();
    shape.hash(&mut h2);
    (format!("{:016x}", h1.finish()), format!("{:016x}", h2.finish()), exact.len())
}

fn attr_cfgs(attrs: &[syn::Attribute]) -> Vec<String> {
    let mut out = Vec::new();
    for a in attrs {
        if a.path().is_ident("cfg") {
            if let syn::Meta::List(l) = &a.meta {
                out.push(l.tokens.to_string());
            }
        } else if a.path().is_ident("cfg_attr") {
            // record cfg_attr conditions that wrap path/test attributes only, for transparency
            if let syn::Meta::List(l) = &a.meta {
                out.push(format!("cfg_attr:{}", l.tokens));
            }
        }
    }
    out
}

fn has_test_attr(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        let p = a.path();
        p.is_ident("test")
            || p.segments.last().map(|s| s.ident == "test").unwrap_or(false) && p.segments.len() > 1
    })
}

fn path_attr(attrs: &[syn::Attribute]) -> Option<String> {
    for a in attrs {
        if a.path().is_ident("path") {
            if let syn::Meta::NameValue(nv) = &a.meta {
                if let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) = &nv.value {
                    return Some(s.value());
                }
            }
        }
    }
    None
}

fn vis_str(v: &syn::Visibility) -> String {
    match v {
        syn::Visibility::Public(_) => "pub".into(),
        syn::Visibility::Restricted(r) => format!("pub({})", r.path.to_token_stream()),
        syn::Visibility::Inherited => "priv".into(),
    }
}

fn span_lines<T: Spanned>(t: &T) -> (usize, usize) {
    let s = t.span();
    (s.start().line, s.end().line)
}

impl Walker {
    fn rel(&self, p: &Path) -> String {
        p.strip_prefix(&self.root).unwrap_or(p).to_string_lossy().replace('\\', "/")
    }

    /// Walk a file module.
    fn walk_file(
        &mut self,
        file: &Path,
        mod_path: String,
        parent: Option<usize>,
        decl: Option<(String, usize)>,
        mut cfgs: Vec<String>,
        mod_rs_like: bool,
        via_path_attr: bool,
    ) {
        let id = self.modules.len();
        let canon = file.to_path_buf();
        let rel = self.rel(file);
        let text = std::fs::read_to_string(file);
        let resolved = text.is_ok();
        self.modules.push(Module {
            id,
            path: mod_path.clone(),
            file: rel.clone(),
            inline: false,
            via_path_attr,
            parent,
            decl_file: decl.as_ref().map(|d| d.0.clone()),
            decl_line: decl.as_ref().map(|d| d.1),
            cfgs: vec![],
            start_line: 1,
            end_line: 0,
            resolved,
            parse_error: None,
        });
        let Ok(text) = text else { return };
        if !self.seen_files.insert(canon) {
            self.modules[id].parse_error = Some("file already included by another mod decl".into());
        }
        self.modules[id].end_line = text.lines().count();
        let parsed = match syn::parse_file(&text) {
            Ok(f) => f,
            Err(e) => {
                self.modules[id].parse_error = Some(e.to_string());
                return;
            }
        };
        cfgs.extend(attr_cfgs(&parsed.attrs));
        self.modules[id].cfgs = cfgs;
        // module directory for children
        let dir = file.parent().unwrap().to_path_buf();
        let child_dir = if mod_rs_like {
            dir.clone()
        } else {
            dir.join(file.file_stem().unwrap())
        };
        self.walk_items(&parsed.items, id, &mod_path, file, &dir, &child_dir, false);
    }

    #[allow(clippy::too_many_arguments)]
    fn walk_items(
        &mut self,
        items: &[syn::Item],
        mod_id: usize,
        mod_path: &str,
        file: &Path,
        file_dir: &Path,
        child_dir: &Path,
        inside_inline: bool,
    ) {
        let rel = self.rel(file);
        for item in items {
            match item {
                syn::Item::Mod(m) => {
                    let name = m.ident.to_string();
                    let cfgs = attr_cfgs(&m.attrs);
                    let child_path = format!("{}::{}", mod_path, name);
                    let (s, e) = span_lines(m);
                    // record the mod decl as an item too
                    self.push_item(mod_id, &rel, "mod", &name, m.ident.span().start().line, s, e,
                        cfgs.clone(), has_test_attr(&m.attrs), vis_str(&m.vis), None, None, None, None);
                    if let Some((_, content)) = &m.content {
                        let id = self.modules.len();
                        self.modules.push(Module {
                            id,
                            path: child_path.clone(),
                            file: rel.clone(),
                            inline: true,
                            via_path_attr: false,
                            parent: Some(mod_id),
                            decl_file: Some(rel.clone()),
                            decl_line: Some(m.ident.span().start().line),
                            cfgs: cfgs.clone(),
                            start_line: s,
                            end_line: e,
                            resolved: true,
                            parse_error: None,
                        });
                        let inner_child_dir = child_dir.join(&name);
                        // path attrs inside inline modules resolve relative to module dir
                        self.walk_items(content, id, &child_path, file, &inner_child_dir, &inner_child_dir, true);
                    } else {
                        let pa = path_attr(&m.attrs);
                        let (target, via) = if let Some(p) = pa {
                            let base = if inside_inline { child_dir } else { file_dir };
                            (Some(base.join(p)), true)
                        } else {
                            let a = child_dir.join(format!("{}.rs", name));
                            let b = child_dir.join(&name).join("mod.rs");
                            if a.exists() {
                                (Some(a), false)
                            } else if b.exists() {
                                (Some(b), false)
                            } else {
                                (None, false)
                            }
                        };
                        match target {
                            Some(t) => {
                                let t = normalize(&t);
                                let mod_rs_like = via
                                    || t.file_name().map(|f| f == "mod.rs").unwrap_or(false);
                                self.walk_file(&t, child_path, Some(mod_id),
                                    Some((rel.clone(), m.ident.span().start().line)), cfgs, mod_rs_like, via);
                            }
                            None => {
                                let id = self.modules.len();
                                self.modules.push(Module {
                                    id,
                                    path: child_path,
                                    file: format!("<unresolved:{}>", name),
                                    inline: false,
                                    via_path_attr: false,
                                    parent: Some(mod_id),
                                    decl_file: Some(rel.clone()),
                                    decl_line: Some(m.ident.span().start().line),
                                    cfgs,
                                    start_line: 0,
                                    end_line: 0,
                                    resolved: false,
                                    parse_error: None,
                                });
                            }
                        }
                    }
                }
                syn::Item::Macro(m) if m.ident.is_none() && m.mac.path.is_ident("include") => {
                    self.record_item(item, mod_id, &rel);
                    // follow include!("lit") or include!(concat!(env!("CARGO_MANIFEST_DIR"), "lit"))
                    let toks = m.mac.tokens.to_string();
                    let lits: Vec<String> = toks
                        .split('"')
                        .enumerate()
                        .filter(|(i, _)| i % 2 == 1)
                        .map(|(_, s)| s.to_string())
                        .filter(|s| s.ends_with(".rs"))
                        .collect();
                    if let Some(lit) = lits.last() {
                        let target = if toks.contains("CARGO_MANIFEST_DIR") {
                            self.root.join(lit.trim_start_matches('/'))
                        } else {
                            file.parent().unwrap().join(lit)
                        };
                        let target = normalize(&target);
                        if let Ok(text) = std::fs::read_to_string(&target) {
                            self.seen_files.insert(target.clone());
                            let trel = self.rel(&target);
                            self.included.push((trel, rel.clone(), m.mac.path.span().start().line, mod_id));
                            if let Ok(parsed) = syn::parse_file(&text) {
                                self.walk_items(&parsed.items, mod_id, mod_path, &target, file_dir, child_dir, inside_inline);
                            }
                        }
                    }
                }
                _ => self.record_item(item, mod_id, &rel),
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push_item(
        &mut self,
        module: usize,
        file: &str,
        kind: &str,
        name: &str,
        ident_line: usize,
        start_line: usize,
        end_line: usize,
        cfgs: Vec<String>,
        is_test: bool,
        vis: String,
        parent_item: Option<usize>,
        self_ty: Option<String>,
        trait_: Option<String>,
        body: Option<TokenStream>,
    ) -> usize {
        let id = self.items.len();
        let (exact_hash, shape_hash, body_tokens) = match body {
            Some(b) => {
                let (a, s, n) = hashes(b);
                (Some(a), Some(s), n)
            }
            None => (None, None, 0),
        };
        self.items.push(Item {
            id,
            module,
            file: file.to_string(),
            kind: kind.to_string(),
            name: name.to_string(),
            ident_line,
            start_line,
            end_line,
            cfgs,
            is_test,
            vis,
            parent_item,
            self_ty,
            trait_,
            exact_hash,
            shape_hash,
            body_tokens,
        });
        id
    }

    fn record_item(&mut self, item: &syn::Item, mod_id: usize, rel: &str) {
        let (s, e) = span_lines(item);
        match item {
            syn::Item::Fn(f) => {
                // body hash covers signature inputs/output + block
                let mut ts = TokenStream::new();
                f.sig.inputs.to_tokens(&mut ts);
                f.sig.output.to_tokens(&mut ts);
                f.block.to_tokens(&mut ts);
                self.push_item(mod_id, rel, "fn", &f.sig.ident.to_string(), f.sig.ident.span().start().line,
                    s, e, attr_cfgs(&f.attrs), has_test_attr(&f.attrs), vis_str(&f.vis), None, None, None, Some(ts));
            }
            syn::Item::Struct(st) => {
                self.push_item(mod_id, rel, "struct", &st.ident.to_string(), st.ident.span().start().line,
                    s, e, attr_cfgs(&st.attrs), false, vis_str(&st.vis), None, None, None,
                    Some(st.fields.to_token_stream()));
            }
            syn::Item::Enum(en) => {
                let mut ts = TokenStream::new();
                for v in &en.variants { v.to_tokens(&mut ts); }
                self.push_item(mod_id, rel, "enum", &en.ident.to_string(), en.ident.span().start().line,
                    s, e, attr_cfgs(&en.attrs), false, vis_str(&en.vis), None, None, None, Some(ts));
            }
            syn::Item::Union(u) => {
                self.push_item(mod_id, rel, "union", &u.ident.to_string(), u.ident.span().start().line,
                    s, e, attr_cfgs(&u.attrs), false, vis_str(&u.vis), None, None, None, None);
            }
            syn::Item::Trait(t) => {
                let tid = self.push_item(mod_id, rel, "trait", &t.ident.to_string(), t.ident.span().start().line,
                    s, e, attr_cfgs(&t.attrs), false, vis_str(&t.vis), None, None, None, None);
                for ti in &t.items {
                    let (is, ie) = span_lines(ti);
                    match ti {
                        syn::TraitItem::Fn(f) => {
                            let body = f.default.as_ref().map(|b| b.to_token_stream());
                            self.push_item(mod_id, rel, "trait_fn", &f.sig.ident.to_string(),
                                f.sig.ident.span().start().line, is, ie, attr_cfgs(&f.attrs), false,
                                "trait".into(), Some(tid), None, Some(t.ident.to_string()), body);
                        }
                        syn::TraitItem::Const(c) => {
                            self.push_item(mod_id, rel, "trait_const", &c.ident.to_string(),
                                c.ident.span().start().line, is, ie, attr_cfgs(&c.attrs), false,
                                "trait".into(), Some(tid), None, Some(t.ident.to_string()), None);
                        }
                        syn::TraitItem::Type(ty) => {
                            self.push_item(mod_id, rel, "trait_type", &ty.ident.to_string(),
                                ty.ident.span().start().line, is, ie, attr_cfgs(&ty.attrs), false,
                                "trait".into(), Some(tid), None, Some(t.ident.to_string()), None);
                        }
                        _ => {}
                    }
                }
            }
            syn::Item::Impl(im) => {
                let self_ty = im.self_ty.to_token_stream().to_string();
                let trait_ = im.trait_.as_ref().map(|t| t.1.to_token_stream().to_string());
                let iid = self.push_item(mod_id, rel, "impl", &self_ty, s, s, e, attr_cfgs(&im.attrs),
                    false, "impl".into(), None, Some(self_ty.clone()), trait_.clone(), None);
                for ii in &im.items {
                    let (is, ie) = span_lines(ii);
                    match ii {
                        syn::ImplItem::Fn(f) => {
                            let mut ts = TokenStream::new();
                            f.sig.inputs.to_tokens(&mut ts);
                            f.sig.output.to_tokens(&mut ts);
                            f.block.to_tokens(&mut ts);
                            self.push_item(mod_id, rel, "impl_fn", &f.sig.ident.to_string(),
                                f.sig.ident.span().start().line, is, ie, attr_cfgs(&f.attrs),
                                has_test_attr(&f.attrs), vis_str(&f.vis), Some(iid), Some(self_ty.clone()),
                                trait_.clone(), Some(ts));
                        }
                        syn::ImplItem::Const(c) => {
                            self.push_item(mod_id, rel, "impl_const", &c.ident.to_string(),
                                c.ident.span().start().line, is, ie, attr_cfgs(&c.attrs), false,
                                vis_str(&c.vis), Some(iid), Some(self_ty.clone()), trait_.clone(), None);
                        }
                        syn::ImplItem::Type(t) => {
                            self.push_item(mod_id, rel, "impl_type", &t.ident.to_string(),
                                t.ident.span().start().line, is, ie, attr_cfgs(&t.attrs), false,
                                vis_str(&t.vis), Some(iid), Some(self_ty.clone()), trait_.clone(), None);
                        }
                        _ => {}
                    }
                }
            }
            syn::Item::Const(c) => {
                self.push_item(mod_id, rel, "const", &c.ident.to_string(), c.ident.span().start().line,
                    s, e, attr_cfgs(&c.attrs), false, vis_str(&c.vis), None, None, None,
                    Some(c.expr.to_token_stream()));
            }
            syn::Item::Static(st) => {
                self.push_item(mod_id, rel, "static", &st.ident.to_string(), st.ident.span().start().line,
                    s, e, attr_cfgs(&st.attrs), false, vis_str(&st.vis), None, None, None, None);
            }
            syn::Item::Type(t) => {
                self.push_item(mod_id, rel, "type", &t.ident.to_string(), t.ident.span().start().line,
                    s, e, attr_cfgs(&t.attrs), false, vis_str(&t.vis), None, None, None, None);
            }
            syn::Item::Macro(m) => {
                let name = m.ident.as_ref().map(|i| i.to_string()).unwrap_or_else(|| {
                    format!("{}!", m.mac.path.to_token_stream())
                });
                let kind = if m.ident.is_some() { "macro_rules" } else { "macro_call" };
                let il = m.ident.as_ref().map(|i| i.span().start().line).unwrap_or(s);
                self.push_item(mod_id, rel, kind, &name, il, s, e, attr_cfgs(&m.attrs), false,
                    "priv".into(), None, None, None, Some(m.mac.tokens.clone()));
            }
            syn::Item::Use(u) => {
                self.push_item(mod_id, rel, "use", "use", s, s, e, attr_cfgs(&u.attrs), false,
                    vis_str(&u.vis), None, None, None, None);
            }
            syn::Item::ExternCrate(x) => {
                self.push_item(mod_id, rel, "extern_crate", &x.ident.to_string(), s, s, e,
                    attr_cfgs(&x.attrs), false, vis_str(&x.vis), None, None, None, None);
            }
            syn::Item::ForeignMod(fm) => {
                self.push_item(mod_id, rel, "foreign_mod", "extern", s, s, e, attr_cfgs(&fm.attrs),
                    false, "priv".into(), None, None, None, None);
            }
            _ => {
                self.push_item(mod_id, rel, "other", "?", s, s, e, vec![], false, "priv".into(),
                    None, None, None, None);
            }
        }
    }
}

fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let root = PathBuf::from(&args[1]);
    let out = &args[2];
    let mut w = Walker { root: root.clone(), modules: vec![], items: vec![], seen_files: HashSet::new(), included: vec![] };
    w.walk_file(&root.join("src/lib.rs"), "crate".into(), None, None, vec![], true, false);
    w.walk_file(&root.join("src/main.rs"), "bin".into(), None, None, vec![], true, false);
    #[derive(Serialize)]
    struct Out<'a> {
        modules: &'a [Module],
        items: &'a [Item],
        included: &'a [(String, String, usize, usize)],
    }
    let s = serde_json::to_string(&Out { modules: &w.modules, items: &w.items, included: &w.included }).unwrap();
    std::fs::write(out, s).unwrap();
    eprintln!("modules={} items={}", w.modules.len(), w.items.len());
}
