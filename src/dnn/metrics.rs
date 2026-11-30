/// Metrics to compare DNN runs.
#[derive(Debug)]
pub struct Metrics {
    /// The accuracy of the DNN's predictions.
    pub accuracy: f64,

    /// The precision of the DNN's predictions.
    pub precision: f64,

    /// The recall of the DNN's predictions.
    pub recall: f64,

    /// The F1 score of the DNN's predictions.
    pub f1: f64,

    /// The number of rows that were used for training the DNN.
    pub train_rows: usize,

    /// The number of rows that were used for testing the DNN.
    pub test_rows: usize,
}

impl Metrics {
    pub fn new(predicted: &[u32], actual: &[u32], train_rows: usize) -> Self {
        // Confusion matrix.
        let (mut true_pos, mut false_pos, mut false_neg, mut true_neg) = (0.0, 0.0, 0.0, 0.0);
        for (&guess, &label) in predicted.iter().zip(actual) {
            match (guess, label) {
                (1, 1) => true_pos += 1.0,
                (_, 1) => false_neg += 1.0,
                (1, _) => false_pos += 1.0,
                _ => true_neg += 1.0,
            }
        }

        let accuracy = Self::ratio(true_pos + true_neg, actual.len() as f64);
        let precision = Self::ratio(true_pos, true_pos + false_pos);
        let recall = Self::ratio(true_pos, true_pos + false_neg);
        let f1 = 2.0 * Self::ratio(precision * recall, precision + recall);

        Self {
            accuracy,
            precision,
            recall,
            f1,
            train_rows,
            test_rows: actual.len(),
        }
    }

    fn ratio(numerator: f64, denominator: f64) -> f64 {
        if denominator == 0.0 {
            0.0
        } else {
            numerator / denominator
        }
    }
}
