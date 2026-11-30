use parallel_k::{
    algorithms::{
        anonymization_algorithm::AnonymizationAlgorithm, incognito::Incognito, mondrian::Mondrian,
    },
    anonymize::Anonymizer,
    data::{
        dataset::Dataset,
        qi::{QIType, QuasiIdentifiers},
    },
    dnn,
};

#[allow(dead_code)]
#[path = "./util/util.rs"]
mod util;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ex: cargo run --release --example dnn -- 10
    // If no value is given, fallback to k=2.
    let k: u32 = match std::env::args().nth(1) {
        Some(arg) => arg.parse()?,
        None => 2,
    };

    let df = util::clean_adult_csv("adult.csv".into())?;

    let qis = QuasiIdentifiers::from_column_names(&[
        (
            "age",
            QIType::Numerical {
                leaf_bucket_size: 1,
            },
        ),
        (
            "workclass",
            QIType::Categorical {
                path_to_json_hierarchy: "taxonomies/workclass.json".into(),
            },
        ),
        (
            "education",
            QIType::Categorical {
                path_to_json_hierarchy: "taxonomies/education.json".into(),
            },
        ),
        (
            "marital-status",
            QIType::Categorical {
                path_to_json_hierarchy: "taxonomies/marital-status.json".into(),
            },
        ),
        (
            "occupation",
            QIType::Categorical {
                path_to_json_hierarchy: "taxonomies/occupation.json".into(),
            },
        ),
        (
            "relationship",
            QIType::Categorical {
                path_to_json_hierarchy: "taxonomies/relationship.json".into(),
            },
        ),
        (
            "race",
            QIType::Categorical {
                path_to_json_hierarchy: "taxonomies/race.json".into(),
            },
        ),
        (
            "gender",
            QIType::Categorical {
                path_to_json_hierarchy: "taxonomies/gender.json".into(),
            },
        ),
    ]);

    let dataset = Dataset::build(&df, &qis)?;
    let raw = dnn::score(&dataset, "income")?;

    print_metrics("Raw", k, raw);

    let anonymizer = Anonymizer::new(dataset, qis);
    let algorithms: [&dyn AnonymizationAlgorithm; 2] =
        [&Mondrian::default(), &Incognito::default()];

    for algorithm in algorithms {
        let name = algorithm.name();
        let result = anonymizer
            .run(algorithm, k)
            .map_err(|err| format!("{name} k={k} failed: {err}"))?;

        let metrics = dnn::score(&result.anonymized_dataset, "income")?;
        print_metrics(name, k, metrics);
    }

    Ok(())
}

fn print_metrics(name: &str, k: u32, metrics: dnn::Metrics) {
    if name == "Raw" {
        println!("[Raw]")
    } else {
        println!("[{name} k={k}]")
    }

    println!(
        "  accuracy -> {:.4}\n  precision -> {:.4}\n  recall -> {:.4}\n  f1 -> {:.4}",
        metrics.accuracy, metrics.precision, metrics.recall, metrics.f1
    );
}
