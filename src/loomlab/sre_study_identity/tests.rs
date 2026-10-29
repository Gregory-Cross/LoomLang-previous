#![allow(non_snake_case)] // Exact author-card selector.
use super::*;
fn decode(text: &str) -> Digest {
    let mut d = [0; 32];
    for (i, b) in d.iter_mut().enumerate() {
        *b = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap();
    }
    d
}
#[test]
fn g08_11_SHA_known_padding_and_canonical_tokens() {
    let cases: &[(usize, &str)] = &[
        (
            0,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            1,
            "ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb",
        ),
        (
            55,
            "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318",
        ),
        (
            56,
            "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a",
        ),
        (
            63,
            "7d3e74a05d7db15bce4ad9ec0658ea98e3f06eeecf16b4c6fff2da457ddc2f34",
        ),
        (
            64,
            "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb",
        ),
        (
            65,
            "635361c48bb9eab14198e76ea8ab7f1a41685d6ad62aa9146d301d4f17eb0ae0",
        ),
        (
            119,
            "31eba51c313a5c08226adf18d4a359cfdfd8d2e816b13f4af952f7ea6584dcfb",
        ),
        (
            120,
            "2f3d335432c70b580af0e8e1b3674a7c020d683aa5f73aaaedfdc55af904c21c",
        ),
        (
            127,
            "c57e9278af78fa3cab38667bef4ce29d783787a2f731d4e12200270f0c32320a",
        ),
        (
            128,
            "6836cf13bac400e9105071cd6af47084dfacad4e5e302c94bfed24e013afb73e",
        ),
        (
            129,
            "c12cb024a2e5551cca0e08fce8f1c5e314555cc3fef6329ee994a3db752166ae",
        ),
        (
            1000,
            "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3",
        ),
        (
            1000000,
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0",
        ),
    ];
    for &(n, expected) in cases {
        let data = vec![b'a'; n];
        assert_eq!(sha256(&data).unwrap(), decode(expected));
        for chunk in [1, 7, 63, 64, 65] {
            let mut h = CanonicalSha256::new();
            for part in data.chunks(chunk) {
                h.update(part).unwrap();
            }
            assert_eq!(h.finish(), decode(expected));
        }
    }
    assert_eq!(
        sha256(b"abc").unwrap(),
        decode("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    );
    assert_eq!(
        generator_seed("SRE-EVAL-0035-v1|train|F1|6|0000").unwrap(),
        15170619700665112973_u64
    );
    assert_eq!(
        generator_seed("SRE-EVAL-0035-v1|train|F5|16|0011").unwrap(),
        12347033901692249518_u64
    );
    assert_eq!(
        generator_seed("SRE-EVAL-0035-v1|calibration|F5|16|0003").unwrap(),
        15670973357883617313_u64
    );
    assert_eq!(
        generator_seed("SRE-EVAL-0035-v1|solver_validation|F5|16|0003").unwrap(),
        17321362301716677666_u64
    );
    assert_eq!(
        generator_seed("SRE-EVAL-0035-v1|joint_test|F7|20|0007").unwrap(),
        18439496133534985913_u64
    );
    assert_eq!(
        ascii_fields(&["SRE-EVAL-0035-v1|bootstrap|0|size_test|F1|20|0|0"]).unwrap(),
        decode("a75d18b2e4f96409e4c60d1012e6d6a82a9853ffa8e9a8a9539f10d44ee01603")
    );
    assert_eq!(
        ascii_fields(&["SRE-EVAL-0035-v1|bootstrap|0|size_test|F1|20|1|0"]).unwrap(),
        decode("73b80326752d24a153d7f1e7bff1c1b84319316aeea54351ca28784ee544c426")
    );
    assert_eq!(
        start_priority("SRE-EVAL-0035-v1|train|F1|6|0000", 0).unwrap(),
        decode("570d5b872a0ebb1d98d1ebf66021b6658dc44edae41b52aa3c51a3754fe9b7c2")
    );
    assert_eq!(
        random_pair_priority("SRE-EVAL-0035-v1|train|F1|6|0000", 0, 3).unwrap(),
        decode("1768136c2d3b0cbb1602280faa8fb0cb115f386e9b89139b646c0fa30545e7e6")
    );
    assert_eq!(
        random_move_priority("SRE-EVAL-0035-v1|train|F1|6|0000", 0, 2, 1, 3).unwrap(),
        decode("6e76b5347619c3361abfb924a50c49ec2baf09fe1939c1206f18fd1f4e447ef8")
    );
    assert_eq!(
        permutation_priority(
            "8fc9428237ea40867a4467ddfc35633f1c706490c510f9fcd19290fa81d81e3d",
            0
        )
        .unwrap(),
        decode("7343ee51a05513b881ecfd5d7bcc969a4841f1618f91f3d75ecb0001ecfa3a16")
    );
    assert_eq!(
        timing_priority("SRE-EVAL-0035-v1|train|F1|6|0000", Track::Work, "FULL").unwrap(),
        decode("f446ee19d714cd7626f90374c9379a5397f1883d97fdc0c452e587df50e26334")
    );
    assert_eq!(
        track_priority("SRE-EVAL-0035-v1|train|F1|6|0000", Track::Wall).unwrap(),
        decode("b8580f3859934cf539eb372c93b5135542f679eff473fce1dfbc59c3ffa878ef")
    );
    for invalid in ["", "a b", "a\nb", "a\0b", "\u{feff}a", "caf\u{e9}"] {
        assert!(ascii_fields(&[invalid]).is_err());
    }
    assert_eq!(
        ascii_fields(&["caf?"]).unwrap(),
        decode("9d400efea01c86bb7bc19a3182023abbbc0a2f9fe926fed69c47605e97d3cc7a")
    );
    assert!(ascii_fields(&[]).is_err());
    assert!(permutation_priority("ABC", 0).is_err());
    let mut h = CanonicalSha256::new();
    h.bytes = MAX_SHA_BYTES;
    let before = h.clone().finish();
    assert_eq!(h.update(b"x"), Err(IdentityError::LengthOverflow));
    assert_eq!(h.finish(), before);
}
