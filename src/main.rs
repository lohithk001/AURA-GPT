
mod dataset;

use anyhow::Result;
use candle_core::{Device, Tensor};

fn main() -> Result<()> {
    println!("\n======================================");
    println!("              AURA GPT");
    println!("    Autonomous Self-Evolving AI");
    println!("======================================");

    println!("\n[DATASET ENGINE]");

    let examples = dataset::load_dataset("data/general_knowledge.jsonl")?;

    println!("[OK] Loaded {} examples", examples.len());

    let counts = dataset::category_counts(&examples);

    println!("\n[CATEGORY DISTRIBUTION]");

    let mut categories: Vec<_> = counts.iter().collect();
    categories.sort_by_key(|(category, _)| *category);

    for (category, count) in categories {
        println!("{}: {}", category, count);
    }

    let split = dataset::split_dataset(&examples)?;

    println!("\n[DATA PREPARATION]");
    println!("[OK] Training examples: {}", split.training.len());
    println!("[OK] Validation examples: {}", split.validation.len());

    println!("\n[TRAINING SAMPLE]");

    if let Some(sample) = split.training.first() {
        println!("{}", sample);
    }

    println!("[INFO] Dataset target: 500");
    println!("[INFO] Current dataset: {}", examples.len());

    println!("\n[NEURAL ENGINE]");

    let device = Device::Cpu;

    let tensor = Tensor::randn(
        0f32,
        1f32,
        (2, 3),
        &device,
    )?;

    println!("[OK] Candle initialized");
    println!("Tensor shape: {:?}", tensor.shape());

    println!("\n======================================");
    println!("       AURA GPT INITIALIZED");
    println!("======================================\n");

    Ok(())
}
