use candle_core::{D, DType, Device, Tensor};
use candle_nn::{Linear, Module, Optimizer, VarBuilder, VarMap, loss, ops};

use super::split::Split;
use super::{DnnError, LABELS};

/// Size of the first hidden layer, picked from 128, 64, and 32 by comparing F1 on the raw dataset.
const FIRST_LAYER_SIZE: usize = 32;

/// Size of the second hidden layer, half of the first one.
const SECOND_LAYER_SIZE: usize = FIRST_LAYER_SIZE / 2;

/// The number of training epochs to do.
const EPOCHS: usize = 500;

/// The learning rate for SGD.
const LEARNING_RATE: f64 = 0.05;

/// Multi layer perceptron.
///
/// Cite: https://huggingface.github.io/candle/training/simplified.html
pub struct Mlp {
    ln1: Linear,
    ln2: Linear,
    ln3: Linear,
}

impl Mlp {
    pub fn train(split: &Split) -> Result<Self, DnnError> {
        // Holds the layer weights, so SGD knows what to train.
        let varmap = VarMap::new();
        let vars = VarBuilder::from_varmap(&varmap, DType::F32, &Device::Cpu);

        let model = Self::new(vars, split.train_features.dim(1)?)?;
        let mut sgd = candle_nn::SGD::new(varmap.all_vars(), LEARNING_RATE)?;

        for _ in 0..EPOCHS {
            // One score per label for every train row.
            let scores = model.forward(&split.train_features)?;

            // Get the loss.
            let log_softmax = ops::log_softmax(&scores, D::Minus1)?;
            let loss = loss::nll(&log_softmax, &split.train_labels)?;

            // Adjust the weights to lower the loss.
            sgd.backward_step(&loss)?;
        }

        Ok(model)
    }

    pub fn forward(&self, features: &Tensor) -> candle_core::Result<Tensor> {
        let hidden = self.ln1.forward(features)?;
        let hidden = hidden.relu()?;

        let hidden = self.ln2.forward(&hidden)?;
        let hidden = hidden.relu()?;

        // Output layer, one score per label for each row.
        self.ln3.forward(&hidden)
    }

    fn new(vars: VarBuilder, num_features: usize) -> candle_core::Result<Self> {
        let ln1 = candle_nn::linear(num_features, FIRST_LAYER_SIZE, vars.pp("ln1"))?;
        let ln2 = candle_nn::linear(FIRST_LAYER_SIZE, SECOND_LAYER_SIZE, vars.pp("ln2"))?;
        let ln3 = candle_nn::linear(SECOND_LAYER_SIZE, LABELS.len(), vars.pp("ln3"))?;
        Ok(Self { ln1, ln2, ln3 })
    }
}
