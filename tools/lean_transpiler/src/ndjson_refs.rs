// Included in ndjson.rs. This audit operates on mutable, unmetered G2 data;
// it makes no authenticated-source or complete-environment assertion. The G3
// retained census supplies the separately typed original-source anchor.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclarationReferenceRole {
    ExpressionConstant,
    ProjectionOwner,
    AllGroup,
    ConstructorOwner,
    ConstructorList,
    RecursorRule,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclarationReferenceOwner {
    Expression(ExprIdx),
    Declaration { record: usize, name: NameIdx },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnresolvedDeclarationReference {
    pub owner: DeclarationReferenceOwner,
    pub role: DeclarationReferenceRole,
    pub target: NameIdx,
    pub position: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclarationReferenceLimits {
    pub work: u64,
    pub rows: u64,
    pub storage_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclarationReferenceError {
    WorkLimit,
    RowLimit,
    StorageLimit,
    InvalidName,
    AllocationFailed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceDisposition {
    UnassessedMutableG2Export,
}
#[derive(Debug)]
pub struct DeclarationReferenceAudit {
    pub rows: Vec<UnresolvedDeclarationReference>,
    pub work: u64,
    pub disposition: ReferenceDisposition,
}
struct ReferenceWork {
    used: u64,
    limit: u64,
}
impl ReferenceWork {
    fn charge(&mut self, n: u64) -> Result<(), DeclarationReferenceError> {
        let next = self
            .used
            .checked_add(n)
            .ok_or(DeclarationReferenceError::WorkLimit)?;
        if next > self.limit {
            return Err(DeclarationReferenceError::WorkLimit);
        }
        self.used = next;
        Ok(())
    }
}
impl ExportFile {
    /// All six named-reference roles, preserving owner, tagged name index and
    /// each list occurrence. No graph recursion and no mutation of all-lists.
    /// Missing from this captured declaration table is not missing from Lean.
    /// Existing unresolved_constants remains expression-constant-only.
    pub fn unresolved_declaration_references(
        &self,
        limits: DeclarationReferenceLimits,
    ) -> Result<DeclarationReferenceAudit, DeclarationReferenceError> {
        use DeclarationReferenceError as E;
        let mut work = ReferenceWork {
            used: 0,
            limit: limits.work,
        };
        let base = self.names.len() as u64;
        if base > limits.storage_bytes {
            return Err(E::StorageLimit);
        }
        work.charge(base)?;
        let mut declared = Vec::new();
        declared
            .try_reserve_exact(self.names.len())
            .map_err(|_| E::AllocationFailed)?;
        declared.resize(self.names.len(), 0u8);
        let mut mark = |name: NameIdx, work: &mut ReferenceWork| -> Result<(), E> {
            work.charge(1)?;
            let slot = declared.get_mut(name.index()).ok_or(E::InvalidName)?;
            *slot = 1;
            Ok(())
        };
        for decl in &self.decls {
            work.charge(1)?;
            match decl {
                DeclRecord::Axiom(r) => mark(r.name, &mut work)?,
                DeclRecord::Def(r) => mark(r.name, &mut work)?,
                DeclRecord::Thm(r) => mark(r.name, &mut work)?,
                DeclRecord::Opaque(r) => mark(r.name, &mut work)?,
                DeclRecord::Quot(r) => mark(r.name, &mut work)?,
                DeclRecord::Inductive(r) => {
                    for t in &r.types {
                        mark(t.name, &mut work)?;
                    }
                    for c in &r.ctors {
                        mark(c.name, &mut work)?;
                    }
                    for t in &r.recs {
                        mark(t.name, &mut work)?;
                    }
                }
            }
        }
        // One count pass, one exact-capacity fill pass. Work is priced again
        // for every pass; rows never use allocator growth as an implicit bound.
        let mut count = 0u64;
        self.visit_declaration_references(&mut work, &mut |r, _| {
            if *declared.get(r.target.index()).ok_or(E::InvalidName)? == 0 {
                count = count.checked_add(1).ok_or(E::RowLimit)?;
                if count > limits.rows {
                    return Err(E::RowLimit);
                }
            }
            Ok(())
        })?;
        let bytes = count
            .checked_mul(std::mem::size_of::<UnresolvedDeclarationReference>() as u64)
            .and_then(|n| n.checked_add(base))
            .ok_or(E::StorageLimit)?;
        if bytes > limits.storage_bytes {
            return Err(E::StorageLimit);
        }
        let cap = usize::try_from(count).map_err(|_| E::StorageLimit)?;
        let mut rows = Vec::new();
        rows.try_reserve_exact(cap)
            .map_err(|_| E::AllocationFailed)?;
        self.visit_declaration_references(&mut work, &mut |r, work| {
            if *declared.get(r.target.index()).ok_or(E::InvalidName)? == 0 {
                work.charge(1)?;
                if rows.len() >= cap {
                    return Err(E::RowLimit);
                }
                rows.push(r);
            }
            Ok(())
        })?;
        if rows.len() != cap {
            return Err(E::RowLimit);
        }
        Ok(DeclarationReferenceAudit {
            rows,
            work: work.used,
            disposition: ReferenceDisposition::UnassessedMutableG2Export,
        })
    }
    fn visit_declaration_references(
        &self,
        work: &mut ReferenceWork,
        emit: &mut impl FnMut(
            UnresolvedDeclarationReference,
            &mut ReferenceWork,
        ) -> Result<(), DeclarationReferenceError>,
    ) -> Result<(), DeclarationReferenceError> {
        use DeclarationReferenceOwner as O;
        use DeclarationReferenceRole as R;
        let mut one = |owner, role, target, position, work: &mut ReferenceWork| {
            work.charge(1)?;
            emit(
                UnresolvedDeclarationReference {
                    owner,
                    role,
                    target,
                    position,
                },
                work,
            )
        };
        for (i, e) in self.exprs.iter().enumerate() {
            work.charge(1)?;
            match e {
                ExprNode::Const { name, .. } => one(
                    O::Expression(ExprIdx(i as u32)),
                    R::ExpressionConstant,
                    *name,
                    0,
                    work,
                )?,
                ExprNode::Proj { type_name, .. } => one(
                    O::Expression(ExprIdx(i as u32)),
                    R::ProjectionOwner,
                    *type_name,
                    0,
                    work,
                )?,
                _ => {}
            }
        }
        for (record, d) in self.decls.iter().enumerate() {
            work.charge(1)?;
            match d {
                DeclRecord::Def(r) => {
                    for (i, n) in r.all.iter().enumerate() {
                        one(
                            O::Declaration {
                                record,
                                name: r.name,
                            },
                            R::AllGroup,
                            *n,
                            i,
                            work,
                        )?;
                    }
                }
                DeclRecord::Thm(r) => {
                    for (i, n) in r.all.iter().enumerate() {
                        one(
                            O::Declaration {
                                record,
                                name: r.name,
                            },
                            R::AllGroup,
                            *n,
                            i,
                            work,
                        )?;
                    }
                }
                DeclRecord::Opaque(r) => {
                    for (i, n) in r.all.iter().enumerate() {
                        one(
                            O::Declaration {
                                record,
                                name: r.name,
                            },
                            R::AllGroup,
                            *n,
                            i,
                            work,
                        )?;
                    }
                }
                DeclRecord::Inductive(r) => {
                    for t in &r.types {
                        work.charge(1)?;
                        let owner = O::Declaration {
                            record,
                            name: t.name,
                        };
                        for (i, n) in t.all.iter().enumerate() {
                            one(owner, R::AllGroup, *n, i, work)?;
                        }
                        for (i, n) in t.ctors.iter().enumerate() {
                            one(owner, R::ConstructorList, *n, i, work)?;
                        }
                    }
                    for c in &r.ctors {
                        work.charge(1)?;
                        one(
                            O::Declaration {
                                record,
                                name: c.name,
                            },
                            R::ConstructorOwner,
                            c.induct,
                            0,
                            work,
                        )?;
                    }
                    for r in &r.recs {
                        work.charge(1)?;
                        let owner = O::Declaration {
                            record,
                            name: r.name,
                        };
                        for (i, n) in r.all.iter().enumerate() {
                            one(owner, R::AllGroup, *n, i, work)?;
                        }
                        for (i, rule) in r.rules.iter().enumerate() {
                            one(owner, R::RecursorRule, rule.ctor, i, work)?;
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}
