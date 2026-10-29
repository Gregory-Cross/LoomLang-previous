//! PROPOSED: Frozen first-study catalog from M R1; descriptors are not feature availability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Raw,
    Reached,
    Proxy,
    Landmark,
    Tree,
    Alpha,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Column {
    pub index: usize,
    pub id: &'static str,
    pub group: Group,
    pub formula: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interaction {
    pub left: usize,
    pub right: usize,
    pub formula: &'static str,
}
pub const SCHEMA_VERSION: &str = "sre-study-m-r1-registry-v1";
pub const PROTOCOL_SHA256: &str =
    "e7502f0a3ac3b736677fe2105cacb41b3e6e24d25a8c8655a34ac4be7214f9dc";
pub const REGISTRY_SHA256: &str =
    "02f4c30042afd84f349de72e6283575c36bf114cac2cc6500bf93aa6f765c509";
pub const COLUMNS: [Column; 64] = [
    Column {
        index: 0,
        id: "cost",
        group: Group::Raw,
        formula: "C[u,v]/s",
    },
    Column {
        index: 1,
        id: "rank_mean",
        group: Group::Raw,
        formula: "(r_u(v)+r_v(u))/2",
    },
    Column {
        index: 2,
        id: "rank_absdiff",
        group: Group::Raw,
        formula: "abs(r_u(v)-r_v(u))",
    },
    Column {
        index: 3,
        id: "rank_min",
        group: Group::Raw,
        formula: "min(r_u(v),r_v(u))",
    },
    Column {
        index: 4,
        id: "cheap_gap_mean",
        group: Group::Raw,
        formula: "((C[u,v]-min_w C[u,w])+(C[u,v]-min_w C[v,w]))/(2*s)",
    },
    Column {
        index: 5,
        id: "ln_n",
        group: Group::Raw,
        formula: "ln(n)",
    },
    Column {
        index: 6,
        id: "endpoint_mean_mean",
        group: Group::Raw,
        formula: "H[z]=mean incident costs / s; (H[u]+H[v])/2",
    },
    Column {
        index: 7,
        id: "endpoint_mean_absdiff",
        group: Group::Raw,
        formula: "H[z]=mean incident costs / s; abs(H[u]-H[v])",
    },
    Column {
        index: 8,
        id: "reached_mean_mean_mean",
        group: Group::Reached,
        formula: "H[z]=mean incident costs / s; A[z]=reached_mean of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; (A[u]+A[v])/2",
    },
    Column {
        index: 9,
        id: "reached_mean_mean_absdiff",
        group: Group::Reached,
        formula: "H[z]=mean incident costs / s; A[z]=reached_mean of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; abs(A[u]-A[v])",
    },
    Column {
        index: 10,
        id: "reached_sd_mean_mean",
        group: Group::Reached,
        formula: "H[z]=mean incident costs / s; A[z]=reached_sd of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; (A[u]+A[v])/2",
    },
    Column {
        index: 11,
        id: "reached_sd_mean_absdiff",
        group: Group::Reached,
        formula: "H[z]=mean incident costs / s; A[z]=reached_sd of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; abs(A[u]-A[v])",
    },
    Column {
        index: 12,
        id: "endpoint_median_mean",
        group: Group::Raw,
        formula: "H[z]=median incident costs / s; (H[u]+H[v])/2",
    },
    Column {
        index: 13,
        id: "endpoint_median_absdiff",
        group: Group::Raw,
        formula: "H[z]=median incident costs / s; abs(H[u]-H[v])",
    },
    Column {
        index: 14,
        id: "reached_mean_median_mean",
        group: Group::Reached,
        formula: "H[z]=median incident costs / s; A[z]=reached_mean of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; (A[u]+A[v])/2",
    },
    Column {
        index: 15,
        id: "reached_mean_median_absdiff",
        group: Group::Reached,
        formula: "H[z]=median incident costs / s; A[z]=reached_mean of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; abs(A[u]-A[v])",
    },
    Column {
        index: 16,
        id: "reached_sd_median_mean",
        group: Group::Reached,
        formula: "H[z]=median incident costs / s; A[z]=reached_sd of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; (A[u]+A[v])/2",
    },
    Column {
        index: 17,
        id: "reached_sd_median_absdiff",
        group: Group::Reached,
        formula: "H[z]=median incident costs / s; A[z]=reached_sd of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; abs(A[u]-A[v])",
    },
    Column {
        index: 18,
        id: "endpoint_mad_mean",
        group: Group::Raw,
        formula: "H[z]=median(abs(cost-median incident cost)) / s; (H[u]+H[v])/2",
    },
    Column {
        index: 19,
        id: "endpoint_mad_absdiff",
        group: Group::Raw,
        formula: "H[z]=median(abs(cost-median incident cost)) / s; abs(H[u]-H[v])",
    },
    Column {
        index: 20,
        id: "reached_mean_mad_mean",
        group: Group::Reached,
        formula: "H[z]=median(abs(cost-median incident cost)) / s; A[z]=reached_mean of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; (A[u]+A[v])/2",
    },
    Column {
        index: 21,
        id: "reached_mean_mad_absdiff",
        group: Group::Reached,
        formula: "H[z]=median(abs(cost-median incident cost)) / s; A[z]=reached_mean of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; abs(A[u]-A[v])",
    },
    Column {
        index: 22,
        id: "reached_sd_mad_mean",
        group: Group::Reached,
        formula: "H[z]=median(abs(cost-median incident cost)) / s; A[z]=reached_sd of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; (A[u]+A[v])/2",
    },
    Column {
        index: 23,
        id: "reached_sd_mad_absdiff",
        group: Group::Reached,
        formula: "H[z]=median(abs(cost-median incident cost)) / s; A[z]=reached_sd of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; abs(A[u]-A[v])",
    },
    Column {
        index: 24,
        id: "endpoint_spread_mean",
        group: Group::Raw,
        formula: "H[z]=(max incident cost-min incident cost)/s; (H[u]+H[v])/2",
    },
    Column {
        index: 25,
        id: "endpoint_spread_absdiff",
        group: Group::Raw,
        formula: "H[z]=(max incident cost-min incident cost)/s; abs(H[u]-H[v])",
    },
    Column {
        index: 26,
        id: "reached_mean_spread_mean",
        group: Group::Reached,
        formula: "H[z]=(max incident cost-min incident cost)/s; A[z]=reached_mean of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; (A[u]+A[v])/2",
    },
    Column {
        index: 27,
        id: "reached_mean_spread_absdiff",
        group: Group::Reached,
        formula: "H[z]=(max incident cost-min incident cost)/s; A[z]=reached_mean of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; abs(A[u]-A[v])",
    },
    Column {
        index: 28,
        id: "reached_sd_spread_mean",
        group: Group::Reached,
        formula: "H[z]=(max incident cost-min incident cost)/s; A[z]=reached_sd of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; (A[u]+A[v])/2",
    },
    Column {
        index: 29,
        id: "reached_sd_spread_absdiff",
        group: Group::Reached,
        formula: "H[z]=(max incident cost-min incident cost)/s; A[z]=reached_sd of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; abs(A[u]-A[v])",
    },
    Column {
        index: 30,
        id: "endpoint_second_gap_mean",
        group: Group::Raw,
        formula: "H[z]=(second entry-first entry in ascending incident multiset)/s; (H[u]+H[v])/2",
    },
    Column {
        index: 31,
        id: "endpoint_second_gap_absdiff",
        group: Group::Raw,
        formula: "H[z]=(second entry-first entry in ascending incident multiset)/s; abs(H[u]-H[v])",
    },
    Column {
        index: 32,
        id: "reached_mean_second_gap_mean",
        group: Group::Reached,
        formula: "H[z]=(second entry-first entry in ascending incident multiset)/s; A[z]=reached_mean of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; (A[u]+A[v])/2",
    },
    Column {
        index: 33,
        id: "reached_mean_second_gap_absdiff",
        group: Group::Reached,
        formula: "H[z]=(second entry-first entry in ascending incident multiset)/s; A[z]=reached_mean of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; abs(A[u]-A[v])",
    },
    Column {
        index: 34,
        id: "reached_sd_second_gap_mean",
        group: Group::Reached,
        formula: "H[z]=(second entry-first entry in ascending incident multiset)/s; A[z]=reached_sd of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; (A[u]+A[v])/2",
    },
    Column {
        index: 35,
        id: "reached_sd_second_gap_absdiff",
        group: Group::Reached,
        formula: "H[z]=(second entry-first entry in ascending incident multiset)/s; A[z]=reached_sd of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; abs(A[u]-A[v])",
    },
    Column {
        index: 36,
        id: "endpoint_min_tie_fraction_mean",
        group: Group::Raw,
        formula: "H[z]=count(incident cost=min incident cost)/(n-1); (H[u]+H[v])/2",
    },
    Column {
        index: 37,
        id: "endpoint_min_tie_fraction_absdiff",
        group: Group::Raw,
        formula: "H[z]=count(incident cost=min incident cost)/(n-1); abs(H[u]-H[v])",
    },
    Column {
        index: 38,
        id: "reached_mean_min_tie_fraction_mean",
        group: Group::Reached,
        formula: "H[z]=count(incident cost=min incident cost)/(n-1); A[z]=reached_mean of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; (A[u]+A[v])/2",
    },
    Column {
        index: 39,
        id: "reached_mean_min_tie_fraction_absdiff",
        group: Group::Reached,
        formula: "H[z]=count(incident cost=min incident cost)/(n-1); A[z]=reached_mean of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; abs(A[u]-A[v])",
    },
    Column {
        index: 40,
        id: "reached_sd_min_tie_fraction_mean",
        group: Group::Reached,
        formula: "H[z]=count(incident cost=min incident cost)/(n-1); A[z]=reached_sd of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; (A[u]+A[v])/2",
    },
    Column {
        index: 41,
        id: "reached_sd_min_tie_fraction_absdiff",
        group: Group::Reached,
        formula: "H[z]=count(incident cost=min incident cost)/(n-1); A[z]=reached_sd of H[w], w!=z, weights1/(1+C[z,w]/s), normalized to sum1; abs(A[u]-A[v])",
    },
    Column {
        index: 42,
        id: "closure_residual",
        group: Group::Proxy,
        formula: "(C[u,v]-Dsp[u,v])/s",
    },
    Column {
        index: 43,
        id: "closure_ratio",
        group: Group::Proxy,
        formula: "Dsp[u,v]/C[u,v]",
    },
    Column {
        index: 44,
        id: "shift",
        group: Group::Proxy,
        formula: "K/s",
    },
    Column {
        index: 45,
        id: "triangle_min",
        group: Group::Proxy,
        formula: "min_{w!=u,v}(C[u,w]+C[w,v]-C[u,v])/s",
    },
    Column {
        index: 46,
        id: "triangle_bad_fraction",
        group: Group::Proxy,
        formula: "count_{w!=u,v}(C[u,w]+C[w,v]<C[u,v])/(n-2)",
    },
    Column {
        index: 47,
        id: "landmark_mean",
        group: Group::Landmark,
        formula: "mean of abs(C[u,w]-C[v,w])/s over ALL w!=u,v; no sampled/hidden coordinates",
    },
    Column {
        index: 48,
        id: "landmark_median",
        group: Group::Landmark,
        formula: "median of abs(C[u,w]-C[v,w])/s over ALL w!=u,v; no sampled/hidden coordinates",
    },
    Column {
        index: 49,
        id: "landmark_max",
        group: Group::Landmark,
        formula: "max of abs(C[u,w]-C[v,w])/s over ALL w!=u,v; no sampled/hidden coordinates",
    },
    Column {
        index: 50,
        id: "landmark_spread",
        group: Group::Landmark,
        formula: "max-min of abs(C[u,w]-C[v,w])/s over ALL w!=u,v; no sampled/hidden coordinates",
    },
    Column {
        index: 51,
        id: "tree_distance",
        group: Group::Tree,
        formula: "d_T(u,v)/s",
    },
    Column {
        index: 52,
        id: "tree_residual",
        group: Group::Tree,
        formula: "(d_T(u,v)-C[u,v])/s",
    },
    Column {
        index: 53,
        id: "tree_stretch",
        group: Group::Tree,
        formula: "d_T(u,v)/C[u,v]",
    },
    Column {
        index: 54,
        id: "tree_member",
        group: Group::Tree,
        formula: "1 iff {u,v} in selected MST",
    },
    Column {
        index: 55,
        id: "tree_degree_mean",
        group: Group::Tree,
        formula: "(deg_T(u)+deg_T(v))/(2*(n-1))",
    },
    Column {
        index: 56,
        id: "tree_degree_absdiff",
        group: Group::Tree,
        formula: "abs(deg_T(u)-deg_T(v))/(n-1)",
    },
    Column {
        index: 57,
        id: "alpha",
        group: Group::Alpha,
        formula: "alpha_zero_root0(u,v)/s",
    },
    Column {
        index: 58,
        id: "alpha_zero",
        group: Group::Alpha,
        formula: "1 iff alpha(u,v)=0",
    },
    Column {
        index: 59,
        id: "alpha_root_incident",
        group: Group::Alpha,
        formula: "1 iff u=0 or v=0",
    },
    Column {
        index: 60,
        id: "proxy_missing",
        group: Group::Proxy,
        formula: "1 iff this whole group is unavailable; numeric values imputed, cause retained outside model",
    },
    Column {
        index: 61,
        id: "landmark_missing",
        group: Group::Landmark,
        formula: "1 iff this whole group is unavailable; numeric values imputed, cause retained outside model",
    },
    Column {
        index: 62,
        id: "tree_missing",
        group: Group::Tree,
        formula: "1 iff this whole group is unavailable; numeric values imputed, cause retained outside model",
    },
    Column {
        index: 63,
        id: "alpha_missing",
        group: Group::Alpha,
        formula: "1 iff this whole group is unavailable; numeric values imputed, cause retained outside model",
    },
];
pub const INTERACTIONS: [Interaction; 11] = [
    Interaction {
        left: 1,
        right: 10,
        formula: "preprocessing_contract: joint original masks; product of retained training-standardized observed parents; product-specific moments, imputation and standardization",
    },
    Interaction {
        left: 42,
        right: 1,
        formula: "preprocessing_contract: joint original masks; product of retained training-standardized observed parents; product-specific moments, imputation and standardization",
    },
    Interaction {
        left: 52,
        right: 1,
        formula: "preprocessing_contract: joint original masks; product of retained training-standardized observed parents; product-specific moments, imputation and standardization",
    },
    Interaction {
        left: 52,
        right: 57,
        formula: "preprocessing_contract: joint original masks; product of retained training-standardized observed parents; product-specific moments, imputation and standardization",
    },
    Interaction {
        left: 47,
        right: 24,
        formula: "preprocessing_contract: joint original masks; product of retained training-standardized observed parents; product-specific moments, imputation and standardization",
    },
    Interaction {
        left: 45,
        right: 24,
        formula: "preprocessing_contract: joint original masks; product of retained training-standardized observed parents; product-specific moments, imputation and standardization",
    },
    Interaction {
        left: 1,
        right: 5,
        formula: "preprocessing_contract: joint original masks; product of retained training-standardized observed parents; product-specific moments, imputation and standardization",
    },
    Interaction {
        left: 60,
        right: 1,
        formula: "preprocessing_contract: joint original masks; product of retained training-standardized observed parents; product-specific moments, imputation and standardization",
    },
    Interaction {
        left: 61,
        right: 1,
        formula: "preprocessing_contract: joint original masks; product of retained training-standardized observed parents; product-specific moments, imputation and standardization",
    },
    Interaction {
        left: 62,
        right: 1,
        formula: "preprocessing_contract: joint original masks; product of retained training-standardized observed parents; product-specific moments, imputation and standardization",
    },
    Interaction {
        left: 63,
        right: 1,
        formula: "preprocessing_contract: joint original masks; product of retained training-standardized observed parents; product-specific moments, imputation and standardization",
    },
];
pub const RAW_INDICES: [usize; 18] = [
    0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 18, 19, 24, 25, 30, 31, 36, 37,
];
