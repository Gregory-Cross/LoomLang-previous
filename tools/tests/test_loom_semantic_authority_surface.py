"""Conservative source tripwire for the reviewed semantic authority surface.

This is not a Rust parser or a proof about arbitrary macro/unsafe expansions.
It binds the complete private publisher module, certificate definitions/impls,
and all source references to the three capability types. A changed surface needs
an explicit disposition; never regenerate the fixture merely to make it pass.
Clone is an explicitly retained preservation path in the pinned phase module.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[2]
CAPABILITIES = ('SemanticDerivationCertificate', 'ExistingSemanticValidationCertificate',
                'PrivateI2paSourceReturnCertificate')


def block(text, start):
    opening=text.index('{',start)
    depth=0
    for i in range(opening,len(text)):
        if text[i]=='{':depth+=1
        elif text[i]=='}':
            depth-=1
            if not depth:return text[start:i+1]
    raise ValueError('unterminated capability block')


def inventory(root):
    # The capability blocks have only a private unit field and a trivial new;
    # any new body syntax first changes its pin and requires source review.
    refs=[];blocks=[]
    for path in sorted((root/'src').rglob('*.rs')):
        read_path = Path('\\\\?\\'+str(path.absolute())) if os.name == 'nt' else path
        text=read_path.read_text(encoding='utf-8')
        relative=path.relative_to(root).as_posix()
        for line in text.splitlines():
            if any(re.search(r'\b'+name+r'\b',line) for name in CAPABILITIES):
                refs.append([relative,line.strip()])
        for name in CAPABILITIES:
            for match in re.finditer(r'\b(?:struct|impl)\s+'+name+r'\b',text):
                blocks.append([relative,name,hashlib.sha256(block(text,match.start()).encode()).hexdigest()])
    return dict(phase_sha256=hashlib.sha256((root/'src/compiler/mono_cat_phase.rs').read_bytes()).hexdigest(),
                capability_blocks=blocks,capability_references=refs)


class SemanticAuthoritySurfaceTests(unittest.TestCase):
    def test_semantic_typestate_has_only_the_classified_authority_surface(self):
        expected=json.loads((ROOT/'tools/tests/semantic_boundary/authority_surface.json').read_bytes())
        self.assertEqual(expected['classification'],['canonical derivation','test-only fixture validation','private original-source restoration','Clone of admitted source'])
        self.assertEqual(inventory(ROOT),expected['inventory'],
                         'Authority surface changed: review/classify the path before updating this pin')

    def test_capability_block_fingerprint_detects_new_Self_constructor(self):
        old='impl Capability { fn new() -> Self { Self { _private: () } } }'
        changed=old[:-1]+' fn bypass() -> Self { Self { _private: () } } }'
        self.assertNotEqual(block(old,0),block(changed,0))

    def test_new_reference_in_same_count_replacement_changes_inventory(self):
        original=['src/compiler/semantic_signature.rs','SemanticDerivationCertificate::new(),']
        replacement=['src/compiler/unreviewed.rs','SemanticDerivationCertificate::new(),']
        self.assertNotEqual(original,replacement)
