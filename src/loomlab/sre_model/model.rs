use super::data::{expand, resolve_interactions};
use super::{
    Dataset, EdgeLabel, EdgeRow, FitConfig, Interaction, ModelError, ObservationWeighting, Scaling,
    Target, finite, sigmoid, valid_name,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub(crate) columns: Vec<String>,
    pub(crate) interactions: Vec<Interaction>,
    pub(crate) means: Vec<f64>,
    pub(crate) scales: Vec<f64>,
    pub(crate) intercept: f64,
    pub(crate) coefficients: Vec<f64>,
    pub(crate) config: FitConfig,
    pub(crate) training_partition: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EdgeScore {
    pub edge: EdgeRow,
    /// PROPOSED: Higher scores favor the chosen support target. This is not an
    /// exact bound, an optimal-tour frequency, or a calibrated probability claim.
    pub score: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Coefficient {
    pub name: String,
    pub expression: String,
    pub standardized_weight: f64,
    pub raw_weight: f64,
    pub training_mean: f64,
    pub training_scale: f64,
}

/// PROPOSED: Caller-selected import bounds; counts are checked before allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportLimits {
    pub max_bytes: usize,
    pub max_terms: usize,
}

impl Model {
    pub fn columns(&self) -> &[String] {
        &self.columns
    }
    pub fn interactions(&self) -> &[Interaction] {
        &self.interactions
    }
    pub fn means(&self) -> &[f64] {
        &self.means
    }
    pub fn scales(&self) -> &[f64] {
        &self.scales
    }
    pub fn standardized_coefficients(&self) -> &[f64] {
        &self.coefficients
    }
    pub fn standardized_intercept(&self) -> f64 {
        self.intercept
    }
    pub fn config(&self) -> &FitConfig {
        &self.config
    }
    pub fn training_partition(&self) -> &str {
        &self.training_partition
    }

    /// SOURCE: Scoring takes features and edge identities only, without labels.
    /// Exact column names/order are required, including otherwise unused fields.
    pub fn score_edges(
        &self,
        columns: &[String],
        rows: &[EdgeRow],
        values: &[f64],
    ) -> Result<Vec<EdgeScore>, ModelError> {
        self.check_columns(columns)?;
        let data = Dataset::new(
            columns.to_vec(),
            rows.to_vec(),
            values.to_vec(),
            vec![EdgeLabel::Unknown; rows.len()],
        )?;
        let products = resolve_interactions(&self.columns, &self.interactions)?;
        data.rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                Ok(EdgeScore {
                    edge: row.clone(),
                    score: self.score_with_products(
                        data.row_values(i).expect("validated row"),
                        &products,
                    )?,
                })
            })
            .collect()
    }

    pub fn score_row(&self, columns: &[String], values: &[f64]) -> Result<f64, ModelError> {
        Ok(sigmoid(self.raw_logit_row(columns, values)?))
    }

    /// PROPOSED: Retain the finite unclipped logit for loss/calibration. A
    /// saturated floating probability cannot be inverted to recover this value.
    pub fn raw_logit_row(&self, columns: &[String], values: &[f64]) -> Result<f64, ModelError> {
        self.check_columns(columns)?;
        if values.len() != columns.len() || values.iter().any(|x| !x.is_finite()) {
            return Err(ModelError::InvalidData("scoring row shape/value".into()));
        }
        let products = resolve_interactions(&self.columns, &self.interactions)?;
        self.logit_with_products(values, &products)
    }

    fn check_columns(&self, columns: &[String]) -> Result<(), ModelError> {
        if columns != self.columns.as_slice() {
            return Err(ModelError::InvalidData(
                "model column schema mismatch".into(),
            ));
        }
        Ok(())
    }

    fn score_with_products(
        &self,
        raw: &[f64],
        products: &[(usize, usize)],
    ) -> Result<f64, ModelError> {
        Ok(sigmoid(self.logit_with_products(raw, products)?))
    }

    fn logit_with_products(
        &self,
        raw: &[f64],
        products: &[(usize, usize)],
    ) -> Result<f64, ModelError> {
        let expanded = expand(raw, products)?;
        let mut logit = self.intercept;
        for (j, value) in expanded.iter().enumerate() {
            let x = finite((*value - self.means[j]) / self.scales[j])?;
            logit = finite(logit + finite(x * self.coefficients[j])?)?;
        }
        Ok(logit)
    }

    pub fn coefficient_table(&self) -> Result<Vec<Coefficient>, ModelError> {
        let mut terms: Vec<_> = self
            .columns
            .iter()
            .map(|n| (n.clone(), n.clone()))
            .collect();
        terms.extend(
            self.interactions
                .iter()
                .map(|p| (p.name.clone(), format!("{} * {}", p.left, p.right))),
        );
        terms
            .into_iter()
            .enumerate()
            .map(|(j, (name, expression))| {
                Ok(Coefficient {
                    name,
                    expression,
                    standardized_weight: self.coefficients[j],
                    raw_weight: finite(self.coefficients[j] / self.scales[j])?,
                    training_mean: self.means[j],
                    training_scale: self.scales[j],
                })
            })
            .collect()
    }

    pub fn raw_intercept(&self) -> Result<f64, ModelError> {
        let mut value = self.intercept;
        for j in 0..self.coefficients.len() {
            value =
                finite(value - finite((self.coefficients[j] / self.scales[j]) * self.means[j])?)?;
        }
        Ok(value)
    }

    /// PROPOSED: Signs explain conditional logit contributions, not causality or
    /// importance independent of correlated columns. Interactions can change
    /// the direction of a base feature's total effect.
    pub fn coefficient_report(&self) -> Result<String, ModelError> {
        let mut result = format!(
            "PROPOSED: Support target {:?}; fitted search guidance.\nSOURCE: Raw intercept {:.17e}.\n",
            self.config.target,
            self.raw_intercept()?
        );
        result.push_str("INFERENCE: Positive weights increase the score as that term rises with other terms fixed; negative weights decrease it. Correlation and interactions limit this interpretation.\n");
        for term in self.coefficient_table()? {
            result.push_str(&format!("SOURCE: {} = {}; standardized weight {:.17e}; raw weight {:.17e}; training mean {:.17e}; scale {:.17e}.\n",
                term.name, term.expression, term.standardized_weight, term.raw_weight, term.training_mean, term.training_scale));
        }
        Ok(result)
    }

    pub(crate) fn validate(&self) -> Result<(), ModelError> {
        let dimensions = self
            .columns
            .len()
            .checked_add(self.interactions.len())
            .ok_or(ModelError::NumericOverflow)?;
        self.config.validate(dimensions)?;
        resolve_interactions(&self.columns, &self.interactions)?;
        if self.means.len() != dimensions
            || self.scales.len() != dimensions
            || self.coefficients.len() != dimensions
            || !valid_name(&self.training_partition)
            || !self.intercept.is_finite()
            || self
                .means
                .iter()
                .chain(&self.coefficients)
                .any(|x| !x.is_finite())
            || self.scales.iter().any(|x| !x.is_finite() || *x <= 0.0)
        {
            return Err(ModelError::InvalidModel(
                "shape, partition, or nonfinite parameter".into(),
            ));
        }
        if self.config.scaling == Scaling::None
            && (self.means.iter().any(|&x| x != 0.0) || self.scales.iter().any(|&x| x != 1.0))
        {
            return Err(ModelError::InvalidModel(
                "unscaled model has fitted scales".into(),
            ));
        }
        Ok(())
    }

    /// SOURCE: ASCII, LF-delimited, versioned text. Finite f64 values use their
    /// exact 16-digit lowercase IEEE-754 bit encodings, preserving every bit.
    pub fn to_text(&self) -> String {
        let target = match self.config.target {
            Target::AnyOptimalTour => "any",
            Target::EveryOptimalTour => "every",
        };
        let scaling = match self.config.scaling {
            Scaling::None => "none",
            Scaling::TrainingStandardDeviation => "standardize",
        };
        let weighting = match self.config.observation_weighting {
            ObservationWeighting::EachEdge => "edge",
            ObservationWeighting::EqualBaseInstance => "base",
        };
        let mut out =
            format!("SRE_MODEL_V0\ntarget\t{target}\nscaling\t{scaling}\nweighting\t{weighting}\n");
        for (key, value) in [
            ("l2", self.config.l2),
            ("positive_weight", self.config.positive_weight),
            ("negative_weight", self.config.negative_weight),
            ("gradient_tolerance", self.config.gradient_tolerance),
        ] {
            out.push_str(&format!("{key}\t{:016x}\n", value.to_bits()));
        }
        out.push_str(&format!(
            "max_iterations\t{}\nmax_terms\t{}\ntraining_partition\t{}\ncolumns\t{}\n",
            self.config.max_iterations,
            self.config.max_terms,
            self.training_partition,
            self.columns.len()
        ));
        for name in &self.columns {
            out.push_str(&format!("feature\t{name}\n"));
        }
        out.push_str(&format!("interactions\t{}\n", self.interactions.len()));
        for term in &self.interactions {
            out.push_str(&format!(
                "product\t{}\t{}\t{}\n",
                term.name, term.left, term.right
            ));
        }
        out.push_str(&format!(
            "parameters\t{}\nintercept\t{:016x}\n",
            self.coefficients.len(),
            self.intercept.to_bits()
        ));
        for j in 0..self.coefficients.len() {
            out.push_str(&format!(
                "term\t{:016x}\t{:016x}\t{:016x}\n",
                self.means[j].to_bits(),
                self.scales[j].to_bits(),
                self.coefficients[j].to_bits()
            ));
        }
        out.push_str("end\n");
        out
    }

    pub fn from_text(text: &str, limits: ImportLimits) -> Result<Self, ModelError> {
        let invalid = || ModelError::InvalidModel("invalid model text".into());
        if text.len() > limits.max_bytes
            || !text.is_ascii()
            || !text.ends_with('\n')
            || text.contains('\r')
        {
            return Err(invalid());
        }
        let mut reader = Reader {
            lines: text.split_terminator('\n'),
        };
        if reader.line()? != "SRE_MODEL_V0" {
            return Err(invalid());
        }
        let target = match reader.value("target")? {
            "any" => Target::AnyOptimalTour,
            "every" => Target::EveryOptimalTour,
            _ => return Err(invalid()),
        };
        let scaling = match reader.value("scaling")? {
            "none" => Scaling::None,
            "standardize" => Scaling::TrainingStandardDeviation,
            _ => return Err(invalid()),
        };
        let observation_weighting = match reader.value("weighting")? {
            "edge" => ObservationWeighting::EachEdge,
            "base" => ObservationWeighting::EqualBaseInstance,
            _ => return Err(invalid()),
        };
        let l2 = read_float(reader.value("l2")?)?;
        let positive_weight = read_float(reader.value("positive_weight")?)?;
        let negative_weight = read_float(reader.value("negative_weight")?)?;
        let gradient_tolerance = read_float(reader.value("gradient_tolerance")?)?;
        let max_iterations = read_count(reader.value("max_iterations")?)?;
        let max_terms = read_count(reader.value("max_terms")?)?;
        let training_partition = reader.value("training_partition")?.to_string();
        let count = read_count(reader.value("columns")?)?;
        if count == 0 || count > limits.max_terms || count > text.len() / 2 {
            return Err(invalid());
        }
        let mut columns = Vec::with_capacity(count);
        for _ in 0..count {
            columns.push(reader.value("feature")?.to_string());
        }
        let nproducts = read_count(reader.value("interactions")?)?;
        let dimensions = count.checked_add(nproducts).ok_or_else(invalid)?;
        if dimensions > limits.max_terms || dimensions > text.len() / 2 {
            return Err(invalid());
        }
        let mut interactions = Vec::with_capacity(nproducts);
        for _ in 0..nproducts {
            let fields = reader.fields("product", 3)?;
            interactions.push(Interaction {
                name: fields[0].into(),
                left: fields[1].into(),
                right: fields[2].into(),
            });
        }
        if read_count(reader.value("parameters")?)? != dimensions {
            return Err(invalid());
        }
        let intercept = read_float(reader.value("intercept")?)?;
        let mut means = Vec::with_capacity(dimensions);
        let mut scales = Vec::with_capacity(dimensions);
        let mut coefficients = Vec::with_capacity(dimensions);
        for _ in 0..dimensions {
            let fields = reader.fields("term", 3)?;
            means.push(read_float(fields[0])?);
            scales.push(read_float(fields[1])?);
            coefficients.push(read_float(fields[2])?);
        }
        if reader.line()? != "end" || reader.lines.next().is_some() {
            return Err(invalid());
        }
        let result = Self {
            columns,
            interactions,
            means,
            scales,
            intercept,
            coefficients,
            config: FitConfig {
                target,
                scaling,
                observation_weighting,
                l2,
                positive_weight,
                negative_weight,
                max_iterations,
                gradient_tolerance,
                max_terms,
            },
            training_partition,
        };
        result.validate()?;
        Ok(result)
    }
}

struct Reader<'a> {
    lines: std::str::SplitTerminator<'a, char>,
}
impl<'a> Reader<'a> {
    fn line(&mut self) -> Result<&'a str, ModelError> {
        self.lines
            .next()
            .ok_or_else(|| ModelError::InvalidModel("truncated text".into()))
    }
    fn fields(&mut self, name: &str, n: usize) -> Result<Vec<&'a str>, ModelError> {
        let mut parts = self.line()?.split('\t');
        if parts.next() != Some(name) {
            return Err(ModelError::InvalidModel("field order/name".into()));
        }
        let fields: Vec<_> = parts.collect();
        if fields.len() != n {
            return Err(ModelError::InvalidModel("field arity".into()));
        }
        Ok(fields)
    }
    fn value(&mut self, name: &str) -> Result<&'a str, ModelError> {
        Ok(self.fields(name, 1)?[0])
    }
}

fn read_float(text: &str) -> Result<f64, ModelError> {
    if text.len() != 16
        || !text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(ModelError::InvalidModel("float encoding".into()));
    }
    let bits = u64::from_str_radix(text, 16)
        .map_err(|_| ModelError::InvalidModel("float encoding".into()))?;
    let value = f64::from_bits(bits);
    if !value.is_finite() {
        return Err(ModelError::InvalidModel("nonfinite float".into()));
    }
    Ok(value)
}

fn read_count(text: &str) -> Result<usize, ModelError> {
    if text.is_empty()
        || !text.bytes().all(|b| b.is_ascii_digit())
        || (text.len() > 1 && text.starts_with('0'))
    {
        return Err(ModelError::InvalidModel("count encoding".into()));
    }
    text.parse()
        .map_err(|_| ModelError::InvalidModel("count overflow".into()))
}
