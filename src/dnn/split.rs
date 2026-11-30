use candle_core::{Device, Tensor};
use polars::prelude::*;

use super::{DnnError, LABELS};
use crate::data::Dataset;

/// Every Nth row is a test row, giving an 80/20 train/test split.
const TEST_EVERY_N: u32 = 5;

/// Train and test rows as tensors.
///
/// Cite: https://huggingface.github.io/candle/training/simplified.html (see: `Dataset`)
pub struct Split {
    pub train_features: Tensor,
    pub train_labels: Tensor,
    pub test_features: Tensor,
    pub test_labels: Tensor,
}

impl Split {
    /// Encode and split `df` into train and test rows.
    ///
    /// # Parameters
    /// - `df`: The DataFrame to split from.
    /// - `label_column`: The name of the label column.
    ///
    /// # Returns
    /// - `Ok(Split)`: The train and test rows split.
    /// - `Err(DnnError)`: An error if the split could not be completed.
    pub fn new(df: &DataFrame, label_column: &str) -> Result<Self, DnnError> {
        let labels = df.column(label_column)?.strict_cast(&DataType::UInt32)?;
        for label in labels.u32()?.into_no_null_iter() {
            if !LABELS.contains(&label) {
                return Err(format!("label {label} is not 0 or 1").into());
            }
        }

        // Every Nth row is a test row, the rest are train rows.
        let ids = df.column(Dataset::ROW_ID_COLUMN)?.u32()?;
        let test_rows = (ids % TEST_EVERY_N).equal(0);
        let train_rows = (ids % TEST_EVERY_N).not_equal(0);

        // All columns except for the row ID and label.
        let features = Self::encode(&df.drop_many([Dataset::ROW_ID_COLUMN, label_column]))?;

        Ok(Self {
            train_features: Self::features_tensor(&features.filter(&train_rows)?)?,
            train_labels: Self::labels_tensor(&labels.filter(&train_rows)?)?,
            test_features: Self::features_tensor(&features.filter(&test_rows)?)?,
            test_labels: Self::labels_tensor(&labels.filter(&test_rows)?)?,
        })
    }

    fn encode(features: &DataFrame) -> Result<DataFrame, DnnError> {
        let mut categorical_columns = Vec::new();
        let mut scaled_columns = Vec::new();

        for column in features.columns() {
            let name = column.name().as_str();
            if column.dtype() == &DataType::String {
                categorical_columns.push(name);
            } else {
                // Standardize columns so big values don't drown out 0 & 1 values.
                // standardized = (original - feature avg) / std
                // cite: https://www.geeksforgeeks.org/machine-learning/standardization-in-machine-learning/
                scaled_columns.push((col(name) - col(name).mean()) / col(name).std(1));
            }
        }

        // Encode categorical columns, e.g, gender -> `gender_Female` and `gender_Male`.
        // cite: https://docs.rs/polars/0.53.0/polars/prelude/trait.DataFrameOps.html#method.to_dummies
        let one_hot = features.columns_to_dummies(categorical_columns, None, false, false)?;
        Ok(one_hot.lazy().with_columns(scaled_columns).collect()?)
    }

    fn features_tensor(features: &DataFrame) -> Result<Tensor, DnnError> {
        let mut columns = Vec::new();

        for column in features.columns() {
            // Weights are f32 so inputs need to be f32 as well.
            let column = column.cast(&DataType::Float32)?;
            let values: Vec<f32> = column.f32()?.into_no_null_iter().collect();
            columns.push(Tensor::new(values.as_slice(), &Device::Cpu)?);
        }

        // Put the columns side by side into one (rows, features) tensor.
        Ok(Tensor::stack(&columns, 1)?)
    }

    fn labels_tensor(labels: &Column) -> Result<Tensor, DnnError> {
        let labels: Vec<u32> = labels.u32()?.into_no_null_iter().collect();
        Ok(Tensor::new(labels.as_slice(), &Device::Cpu)?)
    }
}
