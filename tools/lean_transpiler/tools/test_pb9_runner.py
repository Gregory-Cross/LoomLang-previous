"""Tests for pb9_runner.singleton_pass (stdlib only, no bare assert).

The accepted outputs are Claude C's B1 R1 case.stdout files for the four T0 selectors, byte for byte;
each literal's SHA-256 is checked against the bytes Claude C recorded. Run: python -B test_pb9_runner.py
"""
import hashlib
import os
from pathlib import Path
import sys
import tempfile
import unittest

_HERE = os.path.dirname(os.path.abspath(__file__))
if _HERE not in sys.path:
    sys.path.insert(0, _HERE)
import pb9_runner

LAYOUT = 'g3::tests::pb9_layout_and_peak_plan'
LAYOUT_OUT = (
    '\n'
    'running 1 test\n'
    'test g3::tests::pb9_layout_and_peak_plan ... PB9_LAYOUT\tsource.NameRec\t16\t8\n'
    'PB9_LAYOUT\tsource.LevelRec\t12\t4\n'
    'PB9_LAYOUT\tsource.ExprRec\t24\t8\n'
    'PB9_LAYOUT\tsource.DeclRec\t48\t8\n'
    'PB9_LAYOUT\tsource.TypeRec\t64\t8\n'
    'PB9_LAYOUT\tsource.CtorRec\t48\t8\n'
    'PB9_LAYOUT\tsource.RecRec\t72\t8\n'
    'PB9_LAYOUT\tsource.RuleRec\t16\t8\n'
    'PB9_LAYOUT\tsource.Counts\t88\t8\n'
    'PB9_LAYOUT\tsource.Arenas\t424\t8\n'
    'PB9_LAYOUT\tsource.CheckedSource\t432\t8\n'
    'PB9_LAYOUT\tmetadata.Frame\t8\t4\n'
    'PB9_LAYOUT\tmetadata.Key\t12\t4\n'
    'PB9_LAYOUT\tmetadata.Workspace\t104\t8\n'
    'PB9_LAYOUT\tu8\t1\t1\n'
    'PB9_LAYOUT\tu32\t4\t4\n'
    'PB9_LAYOUT\tu64\t8\t8\n'
    'PB9_LAYOUT\tusize\t8\t8\n'
    'PB9_LAYOUT\tAccount\t192\t8\n'
    'PB9_LAYOUT\tG3Limits\t160\t8\n'
    'PB9_LAYOUT\tRetentionCensus\t248\t8\n'
    'PB9_LAYOUT\tRetainedSource\t592\t8\n'
    'PB9_LAYOUT\tDeclarationReference\t24\t4\n'
    'PB9_LAYOUT\tMetadataRow\t16\t4\n'
    'PB9_LAYOUT\tDeclarationRow\t20\t4\n'
    'PB9_LAYOUT\tMetadataView\t80\t8\n'
    'PB9_LAYOUT\tRetainedDependencies\t80\t8\n'
    'PB9_LAYOUT\tRetentionReceipt\t32\t8\n'
    'PB9_LAYOUT\tJson\t32\t8\n'
    'PB9_LAYOUT\tJsonObjectPair\t56\t8\n'
    'PB9_LAYOUT\tString\t24\t8\n'
    'PB9_LAYOUT\tVecU32\t24\t8\n'
    'PB9_ARENA\tnames\t69\t16\t69\n'
    'PB9_ARENA\tlevels\t9\t12\t9\n'
    'PB9_ARENA\texprs\t432\t24\t432\n'
    'PB9_ARENA\tdecls\t20\t48\t20\n'
    'PB9_ARENA\tdecl_lines\t20\t4\t20\n'
    'PB9_ARENA\ttypes\t7\t64\t7\n'
    'PB9_ARENA\tctors\t7\t48\t7\n'
    'PB9_ARENA\trecs\t7\t72\t7\n'
    'PB9_ARENA\trules\t7\t16\t7\n'
    'PB9_ARENA\tchildren\t106\t4\t106\n'
    'PB9_ARENA\ttext\t364\t1\t364\n'
    'PB9_ARENA\tname_index\t68\t4\t68\n'
    'PB9_ARENA\tdeclared\t34\t4\t34\n'
    'PB9_PEAK\t27\t394\t1388\t16\t8\t374\t1809\n'
    'ok\n'
    '\n'
    'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 102 filtered out; finished in 0.01s\n'
    '\n'
)
LAYOUT_SHA256 = '9f98dbc1c1fe878b1b1435028a4c6875d3de28ad0f586de43fc317e81f958fdb'

EXACT = 'g3::tests::pb9_b0_t0_metadata_exact_one_short_and_sticky_cleanup'
EXACT_OUT = (
    '\n'
    'running 1 test\n'
    'test g3::tests::pb9_b0_t0_metadata_exact_one_short_and_sticky_cleanup ... ok\n'
    '\n'
    'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 102 filtered out; finished in 0.09s\n'
    '\n'
)
EXACT_SHA256 = 'f892e05f3982b149b3fd802deaccdd090e18b4c0cb01f8f76d4e7b952c1c54f1'

ORACLE = 'g3::tests::pb9_b0_single_metadata_oracle_is_separate_from_full_g2'
ORACLE_OUT = (
    '\n'
    'running 1 test\n'
    'test g3::tests::pb9_b0_single_metadata_oracle_is_separate_from_full_g2 ... ok\n'
    '\n'
    'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 102 filtered out; finished in 0.00s\n'
    '\n'
)
ORACLE_SHA256 = '98a8a7b2990f0bd45239559de4097f0968b56e74bf0eaaaf13b52ba7cb030d3c'

RETENTION = 'g3::tests::pb9_authentic_t0_retention'
RETENTION_OUT = (
    '\n'
    'running 1 test\n'
    'test g3::tests::pb9_authentic_t0_retention ... ok\n'
    '\n'
    'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 102 filtered out; finished in 0.01s\n'
    '\n'
)
RETENTION_SHA256 = 'af918ddf45f16ea532a7ab9be9f632dd3c28ab3d20e4fbe37d836bf10c0a97a8'

OBSERVED = [(LAYOUT, LAYOUT_OUT, LAYOUT_SHA256), (EXACT, EXACT_OUT, EXACT_SHA256),
            (ORACLE, ORACLE_OUT, ORACLE_SHA256), (RETENTION, RETENTION_OUT, RETENTION_SHA256)]
OTHER = 'g3::tests::pb9_authentic_t0_and_s_custody'
# Codex N's N0035-R01 counterexamples, byte for byte: an ignored form under an exact passing summary.
N0035_R01 = [
    ('\nrunning 1 test\ntest g3::tests::pb9_b0_t0_metadata_exact_one_short_and_sticky_cleanup ... ignored, ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 102 filtered out; finished in 0.01s\n\n',
     'c683f8fa926bd76a0bcd2acc5c24cac3d1556466ab093e574d35232b8fcf520f'),
    ('\nrunning 1 test\ntest g3::tests::pb9_b0_t0_metadata_exact_one_short_and_sticky_cleanup ... ignored, look\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 102 filtered out; finished in 0.01s\n\n',
     'e53c3d2cc752cf8b9e02c273a36e44256016a3dcc0b2228fd16df05604d70d2c'),
    ('\nrunning 1 test\ntest g3::tests::pb9_b0_t0_metadata_exact_one_short_and_sticky_cleanup ... ignored, requires hook\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 102 filtered out; finished in 0.01s\n\n',
     'f8926343d380cd4170645c60863e194cf6e1d1de86c38bc7528e0ce5bb95b9bd'),
    ('\nrunning 1 test\ntest g3::tests::pb9_b0_t0_metadata_exact_one_short_and_sticky_cleanup ... ignored, rerun after check ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 102 filtered out; finished in 0.01s\n\n',
     '9a56fba9513c358186db292d39de0a3397d2a615d58438bca8fe05d346f93f98'),
    ('\nrunning 1 test\ntest g3::tests::pb9_b0_t0_metadata_exact_one_short_and_sticky_cleanup ... ignored, NOT ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 102 filtered out; finished in 0.01s\n\n',
     '5a6e029d239e5395154eb8f2ea1db31484075e8723df7270059299dd58b566e0'),
]


def summary(verdict='ok', passed=1, failed=0, ignored=0, measured=0):
    return 'test result: %s. %d passed; %d failed; %d ignored; %d measured; 102 filtered out; finished in 0.01s' % (
        verdict, passed, failed, ignored, measured)


def libtest(after_start, selector=EXACT, closing=None):
    """Header, our start line, the case's output and result token, then the blank line and summary block."""
    return '\nrunning 1 test\ntest ' + selector + ' ... ' + after_start + '\n\n' + (closing or summary()) + '\n\n'


class SingletonPassTests(unittest.TestCase):
    def setUp(self):
        self.scratch = tempfile.TemporaryDirectory(prefix='pb9-parser-')
        self.path = Path(self.scratch.name) / 'case.stdout'

    def tearDown(self):
        self.scratch.cleanup()

    def check(self, raw, selector):
        self.path.write_bytes(raw if isinstance(raw, bytes) else raw.encode('utf-8'))
        pb9_runner.singleton_pass(self.path, selector)

    def refuse(self, raw, selector, message):
        with self.assertRaises(ValueError) as caught:
            self.check(raw, selector)
        self.assertEqual(str(caught.exception), message)

    def test_observed_outputs_are_the_recorded_bytes(self):
        for _, text, digest in OBSERVED:
            self.assertEqual(hashlib.sha256(text.encode('utf-8')).hexdigest(), digest)

    def test_observed_outputs_accepted(self):
        for selector, text, _ in OBSERVED:
            with self.subTest(selector=selector):
                self.check(text, selector)

    def test_shared_start_line_accepted(self):
        # The case's first output line shares the start line; its token follows on a later line.
        self.check(libtest('PB9_LAYOUT\tu8\t1\t1\nPB9_PEAK\t1\nok'), EXACT)

    def test_token_glued_to_output_accepted(self):
        # Output without a final newline: the token is appended to that output line.
        self.check(libtest('PB9_PEAK\t1ok'), EXACT)

    def test_second_test_start_refused(self):
        text = EXACT_OUT.replace(' ... ok\n', ' ... ok\ntest ' + OTHER + ' ... ok\n', 1)
        self.refuse(text, EXACT, 'wrong/non-singleton outcome')

    def test_output_repeating_our_start_refused(self):
        self.refuse(libtest('out\ntest ' + EXACT + ' ... ok\nok'), EXACT, 'wrong/non-singleton outcome')

    def test_two_passed_refused(self):
        text = ('\nrunning 2 tests\ntest ' + EXACT + ' ... ok\ntest ' + OTHER + ' ... ok\n\n'
                + summary(passed=2) + '\n\n')
        self.refuse(text, EXACT, 'wrong/non-singleton outcome')

    def test_wrong_or_prefix_selector_refused(self):
        self.refuse(EXACT_OUT, LAYOUT, 'wrong/non-singleton outcome')
        self.refuse(EXACT_OUT, 'g3::tests::pb9_b0_t0_metadata_exact', 'wrong/non-singleton outcome')

    def test_failed_case_refused(self):
        closing = 'failures:\n    ' + EXACT + '\n\n' + summary('FAILED', passed=0, failed=1)
        self.refuse(libtest('FAILED', closing=closing), EXACT, 'missing singleton summary')

    def test_failed_token_refused_even_with_ok_summary(self):
        self.refuse(libtest('out\nFAILED'), EXACT, 'case result not ok: FAILED')

    def test_ignored_case_refused(self):
        self.refuse(libtest('ignored', closing=summary(passed=0, ignored=1)), EXACT, 'missing singleton summary')
        self.refuse(libtest('ignored'), EXACT, 'case result not ok: ignored')
        self.refuse(libtest('ignored, needs the S fixture'), EXACT, 'case result not ok: ignored')

    def test_ignored_reason_counterexamples_refused(self):
        for text, digest in N0035_R01:
            with self.subTest(case=text.split(' ... ')[1].split('\n')[0]):
                self.assertEqual(hashlib.sha256(text.encode('utf-8')).hexdigest(), digest)
                self.refuse(text, EXACT, 'case result not ok: ignored')

    def test_ignored_text_before_the_token_line_accepted(self):
        # Only the token's own line is decided; earlier case output may mention an ignored form.
        self.check(libtest('PB9 skipped 0, ignored, none\nok'), EXACT)

    def test_missing_token_refused(self):
        self.refuse(libtest('PB9_PEAK\t1'), EXACT, 'case result not ok: missing token')

    def test_missing_or_different_summary_refused(self):
        self.refuse('\nrunning 1 test\ntest ' + EXACT + ' ... ok\n\n', EXACT, 'missing singleton summary')
        self.refuse(libtest('ok', closing=summary(measured=1)), EXACT, 'missing singleton summary')
        self.refuse(libtest('ok', closing=summary(passed=1, failed=1)), EXACT, 'missing singleton summary')
        self.refuse(libtest('ok', closing='test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured'), EXACT,
                    'missing singleton summary')
        self.refuse(EXACT_OUT + 'trailing\n', EXACT, 'missing singleton summary')

    def test_interleaved_output_hiding_a_failure_refused(self):
        # The case prints a passing tail of its own; libtest then reports the real failure.
        fake = 'out\nok\n\n' + summary() + '\n\nFAILED'
        closing = 'failures:\n    ' + EXACT + '\n\n' + summary('FAILED', passed=0, failed=1)
        self.refuse(libtest(fake, closing=closing), EXACT, 'missing singleton summary')

    def test_crlf_and_non_utf8_refused(self):
        self.refuse(EXACT_OUT.replace('\n', '\r\n'), EXACT, 'wrong/non-singleton outcome')
        with self.assertRaises(UnicodeDecodeError):
            self.check(EXACT_OUT.encode('utf-8').replace(b' ... ok', b' ... \xffok'), EXACT)


if __name__ == '__main__':
    unittest.main()
