use crate::{
    digest,
    driver::RunFailure,
    profile::{Profile, ProfileFailure},
};
use cw4a_reference::{Counters, KernelBudget, Meter, Stage};
pub struct SourceMember {
    pub path: &'static str,
    pub bytes: &'static [u8],
    pub digest: &'static str,
}
pub const SOURCE_BINDING: &str =
    "library-source-bindings-v1:f1c5f822a115d2e4c4921ddb789e76eeea03566994e09a38b6ff3626ac540512";
pub const MEMBERS: &[SourceMember] = &[
    SourceMember {
        path: "research/cw4a-reference/Cargo.lock",
        bytes: include_bytes!("../../cw4a-reference/Cargo.lock"),
        digest: "4f20256d9c649baef5bb1711307f8644a4360e7753af827fa89767cdeafaa71e",
    },
    SourceMember {
        path: "research/cw4a-reference/Cargo.toml",
        bytes: include_bytes!("../../cw4a-reference/Cargo.toml"),
        digest: "285e4b47d4d0542d33f8c43bba91f6e22cd777f5311331d52cd8211437e83715",
    },
    SourceMember {
        path: "research/cw4a-reference/README.md",
        bytes: include_bytes!("../../cw4a-reference/README.md"),
        digest: "d549a56a1f0aaaf215d13a2eb03395612f8cbdd831d6bb382b5c880e365ade62",
    },
    SourceMember {
        path: "research/cw4a-reference/REFERENCE_CONTROL.md",
        bytes: include_bytes!("../../cw4a-reference/REFERENCE_CONTROL.md"),
        digest: "7a3909f107bcfc37e15c7e3f224389b6a403f4ae0fcb833d4cd41cd3583eb6aa",
    },
    SourceMember {
        path: "research/cw4a-reference/src/budget.rs",
        bytes: include_bytes!("../../cw4a-reference/src/budget.rs"),
        digest: "230e5c788bed221fc9eda3fcd1f2b885d7dbb749bf25f01092ebc1e2d88037ae",
    },
    SourceMember {
        path: "research/cw4a-reference/src/experiment.rs",
        bytes: include_bytes!("../../cw4a-reference/src/experiment.rs"),
        digest: "a02071536f5b1a2843a71e038decd2d4ddcd123f62d9481f2b88c3cd1b07aaa8",
    },
    SourceMember {
        path: "research/cw4a-reference/src/kernel.rs",
        bytes: include_bytes!("../../cw4a-reference/src/kernel.rs"),
        digest: "29ace7177f441f8f11960596affdb905a18192ca89c9a0b69e23ecb675843407",
    },
    SourceMember {
        path: "research/cw4a-reference/src/lib.rs",
        bytes: include_bytes!("../../cw4a-reference/src/lib.rs"),
        digest: "0839695f5a01b90b972ce4409b86f5dc17d7ef59db51234c18a4b191ff123fe4",
    },
    SourceMember {
        path: "research/cw4a-reference/src/model.rs",
        bytes: include_bytes!("../../cw4a-reference/src/model.rs"),
        digest: "2ed31cadff2d776531d98393236b5ce8494c36058d5032e77a7b67455bad7b09",
    },
    SourceMember {
        path: "research/cw4a-reference/src/reference_control.rs",
        bytes: include_bytes!("../../cw4a-reference/src/reference_control.rs"),
        digest: "04ebde286e90ede0e0e0abe0dce13ce6acc9d2a881f95c9bab3acfb67da3ed84",
    },
    SourceMember {
        path: "research/cw4a-reference/tests/calibration.rs",
        bytes: include_bytes!("../../cw4a-reference/tests/calibration.rs"),
        digest: "739d21438755f3c9c5721a56b5e346eaa09af7072930746a1dde32c159e9c476",
    },
    SourceMember {
        path: "research/cw4a-reference/tests/reference_control.rs",
        bytes: include_bytes!("../../cw4a-reference/tests/reference_control.rs"),
        digest: "17dcbc7ccdb12d75e1961a40662f13812493f1f27a309f293a06c3270c73cf37",
    },
    SourceMember {
        path: "src/external_tsp_checker/Cargo.lock",
        bytes: include_bytes!("../../../src/external_tsp_checker/Cargo.lock"),
        digest: "751b5277c2f4d83d8c03e4d310316f8d4f8896d3744a41c75bb4dc218ae13c53",
    },
    SourceMember {
        path: "src/external_tsp_checker/Cargo.toml",
        bytes: include_bytes!("../../../src/external_tsp_checker/Cargo.toml"),
        digest: "7a65e34b8d18b96040fcd6961a5e51eaf8a3c5ba26c8120150d68ed64f4a28cc",
    },
    SourceMember {
        path: "src/external_tsp_checker/src/association.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/src/association.rs"),
        digest: "0676325f9b62fcec37058de45c40c30711f8d369a7e1951340d39934624e92c9",
    },
    SourceMember {
        path: "src/external_tsp_checker/src/atom.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/src/atom.rs"),
        digest: "ba583b756bc3cf54d164e596212776d75e19f0c2434396f8ed511576b516ca84",
    },
    SourceMember {
        path: "src/external_tsp_checker/src/codec.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/src/codec.rs"),
        digest: "2e2db861a0d4e6d5852cd71ad19ffae46c4a53ecd00b459b44b5e3c8a80bd10e",
    },
    SourceMember {
        path: "src/external_tsp_checker/src/lib.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/src/lib.rs"),
        digest: "8e28b29f6f301d782c7b0545a7ba186d83216e1b0f5e29ef499b12fe0cbcac63",
    },
    SourceMember {
        path: "src/external_tsp_checker/src/main.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/src/main.rs"),
        digest: "e7f1674cf0ffaa610723af44c227f40e395a0e2c8c930e8aed36842a31d46078",
    },
    SourceMember {
        path: "src/external_tsp_checker/src/meter.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/src/meter.rs"),
        digest: "c1839543cfd84752c34a1dbf2397abc259511f0c8fb8aade56ec986c23e592b8",
    },
    SourceMember {
        path: "src/external_tsp_checker/src/model.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/src/model.rs"),
        digest: "8e7e527c67acd120c06c0c96b1e0de8f3a88c21b820e6f4b43c6f2c7e4931396",
    },
    SourceMember {
        path: "src/external_tsp_checker/src/one_tree.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/src/one_tree.rs"),
        digest: "ae1c05b55c8b5e84623028ac1f2e3a4f96c330e31412cf52a7544912b149b46c",
    },
    SourceMember {
        path: "src/external_tsp_checker/src/tour.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/src/tour.rs"),
        digest: "e0bf4bdee96b6863dc236236516b5300aa9db85675d15806d7746cb661da9a87",
    },
    SourceMember {
        path: "src/external_tsp_checker/tests/atom_lift.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/tests/atom_lift.rs"),
        digest: "18019e751f89cbdcbf68c6c0f182de5237a5924de67d46891863c97f449a0cbf",
    },
    SourceMember {
        path: "src/external_tsp_checker/tests/custody_controls.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/tests/custody_controls.rs"),
        digest: "5fe20aa92082cca1b2b16c506d2ce9a04fa0b299019fed9500d3690ae6199439",
    },
    SourceMember {
        path: "src/external_tsp_checker/tests/request_binding.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/tests/request_binding.rs"),
        digest: "201ae9767707377feb6e8c827950e34d25145777ea61ade4f3af76de05625d91",
    },
    SourceMember {
        path: "src/external_tsp_checker/tests/resource_controls.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/tests/resource_controls.rs"),
        digest: "0cdbb671e84b55e81eced592a74cefc734726bcbe0566ea70b1c4a7b7bee05b1",
    },
    SourceMember {
        path: "src/external_tsp_checker/tests/verification_math.rs",
        bytes: include_bytes!("../../../src/external_tsp_checker/tests/verification_math.rs"),
        digest: "e2d87fc70f6b74b2948b47ebba0321ea396cafcd6525b4ba34fa2ae287d6f5f3",
    },
];
/// Source hashes bind the path crates compiled into this artifact. They do not
/// authenticate owner permission, physical profile or a mathematical verdict.
#[derive(Debug)]
pub struct BindingFailure {
    pub cause: RunFailure,
    pub prefix: Counters,
}
pub fn verify(profile: &Profile) -> Result<Counters, BindingFailure> {
    let empty = Meter::new(KernelBudget {
        work: 0,
        requested_payload_bytes: 0,
        proposals: 0,
    })
    .counters();
    let parse = (|| -> Result<KernelBudget, RunFailure> {
        Ok(KernelBudget {
            work: profile
                .field("source_binding_work_cap")?
                .parse()
                .map_err(|_| ProfileFailure::Population)?,
            requested_payload_bytes: profile
                .field("source_binding_payload_cap_bytes")?
                .parse()
                .map_err(|_| ProfileFailure::Population)?,
            proposals: 0,
        })
    })();
    let budget = parse.map_err(|cause| BindingFailure {
        cause,
        prefix: empty,
    })?;
    let mut meter = Meter::new(budget);
    let result = (|| -> Result<(), RunFailure> {
        if profile.field("build_source_bindings")? != SOURCE_BINDING {
            return Err(RunFailure::Binding);
        }

        for m in MEMBERS {
            meter.charge(
                Stage::Admission,
                u64::try_from(m.bytes.len()).map_err(|_| RunFailure::Arithmetic)?,
            )?;
            meter.charge(Stage::Admission, 64)?;
            let d = digest::sha256(m.bytes);
            let expected = m.digest.as_bytes();
            const HEX: &[u8; 16] = b"0123456789abcdef";
            if expected.len() != 64 {
                return Err(RunFailure::Binding);
            }
            for (i, &b) in d.iter().enumerate() {
                if expected[2 * i] != HEX[usize::from(b >> 4)]
                    || expected[2 * i + 1] != HEX[usize::from(b & 15)]
                {
                    return Err(RunFailure::Binding);
                }
            }
        }
        Ok(())
    })();
    let prefix = meter.counters();
    match result {
        Ok(()) => Ok(prefix),
        Err(cause) => Err(BindingFailure { cause, prefix }),
    }
}
