
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, Deserialize)]
pub struct Example {
    pub id: String,
    pub category: String,
    pub question: String,
    pub answer: String,
}

pub struct DatasetSplit {
    pub training: Vec<String>,
    pub validation: Vec<String>,
}

pub fn load_dataset(path: &str) -> Result<Vec<Example>> {
    let file = File::open(path)
        .with_context(|| format!("Could not open dataset: {path}"))?;

    let reader = BufReader::new(file);
    let mut examples = Vec::new();
    let mut seen_ids = HashSet::new();

    for (index, line) in reader.lines().enumerate() {
        let line = line.context("Failed to read dataset line")?;

        if line.trim().is_empty() {
            continue;
        }

        let example: Example = serde_json::from_str(&line)
            .with_context(|| format!("Invalid JSON at line {}", index + 1))?;

        ensure!(!example.id.trim().is_empty(), "Empty ID at line {}", index + 1);
        ensure!(!example.category.trim().is_empty(), "Empty category at line {}", index + 1);
        ensure!(!example.question.trim().is_empty(), "Empty question at line {}", index + 1);
        ensure!(!example.answer.trim().is_empty(), "Empty answer at line {}", index + 1);

        ensure!(
            seen_ids.insert(example.id.clone()),
            "Duplicate ID found: {}",
            example.id
        );

        examples.push(example);
    }

    ensure!(!examples.is_empty(), "Dataset is empty");

    Ok(examples)
}

pub fn category_counts(examples: &[Example]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();

    for example in examples {
        *counts.entry(example.category.clone()).or_insert(0) += 1;
    }

    counts
}

pub fn prepare_text(example: &Example) -> String {
    format!(
        "Question: {}\nAnswer: {}\n\n",
        example.question.trim(),
        example.answer.trim()
    )
}

pub fn split_dataset(examples: &[Example]) -> Result<DatasetSplit> {
    ensure!(
        examples.len() >= 2,
        "At least two examples are required for a training/validation split"
    );

    let split_index = (examples.len() * 90 / 100).max(1);

    ensure!(
        split_index < examples.len(),
        "Validation dataset cannot be empty"
    );

    let training = examples[..split_index]
        .iter()
        .map(prepare_text)
        .collect();

    let validation = examples[split_index..]
        .iter()
        .map(prepare_text)
        .collect();

    Ok(DatasetSplit {
        training,
        validation,
    })
}
