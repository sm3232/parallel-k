mod metrics;
mod model;
mod split;

use candle_core::D;

use crate::data::Dataset;

pub use metrics::Metrics;
use model::Mlp;
use split::Split;

/// Error returned from DNN operations.
///
/// Not `Send + Sync`, so callers that return `Box<dyn Error>` can use `?` on it.
pub type DnnError = Box<dyn std::error::Error>;

/// Labels the DNN can predict.
const LABELS: [u32; 2] = [0, 1];

/// Train a new DNN on a dataset and score it on its test rows.
///
/// # Parameters
/// - `dataset`: The dataset to train and score the DNN on.
/// - `label_column`: The name of the column to predict.
///
/// # Returns
/// - `Ok(Metrics)`: The metrics of the DNN's predictions on the test rows.
/// - `Err(DnnError)`: An error if scoring didn't succeed.
pub fn score(dataset: &Dataset, label_column: &str) -> Result<Metrics, DnnError> {
    let df = &dataset.df;
    if df.column(label_column).is_err() {
        return Err(format!("label column '{label_column}' not found").into());
    }

    if df.columns().iter().any(|col| col.null_count() > 0) {
        return Err("dataset contains null values".into());
    }

    let split = Split::new(df, label_column)?;
    let model = Mlp::train(&split)?;

    // cite: https://huggingface.github.io/candle/training/simplified.html
    let scores = model.forward(&split.test_features)?;
    let predicted: Vec<u32> = scores.argmax(D::Minus1)?.to_vec1()?;
    let actual: Vec<u32> = split.test_labels.to_vec1()?;
    let train_rows = split.train_labels.dims1()?;

    Ok(Metrics::new(&predicted, &actual, train_rows))
}
