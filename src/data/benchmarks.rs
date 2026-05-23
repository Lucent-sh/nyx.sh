#[derive(Debug, Clone, Copy)]
pub struct BenchmarkRecord {
    pub name: &'static str,
    pub measures: &'static str,
}

pub const BENCHMARKS: &[BenchmarkRecord] = &[
    BenchmarkRecord { name: "MMLU", measures: "General knowledge, 5-shot" },
    BenchmarkRecord { name: "MMLU-Pro", measures: "Harder knowledge reasoning" },
    BenchmarkRecord { name: "HumanEval", measures: "Python code generation, pass@1" },
    BenchmarkRecord { name: "MBPP", measures: "Python programming" },
    BenchmarkRecord { name: "SWE-bench Verified", measures: "Real-world software engineering" },
    BenchmarkRecord { name: "GPQA Diamond", measures: "Graduate-level science QA" },
    BenchmarkRecord { name: "MATH", measures: "Mathematical reasoning" },
    BenchmarkRecord { name: "AIME 2024", measures: "Competitive math" },
    BenchmarkRecord { name: "AIME 2025", measures: "Competitive math" },
    BenchmarkRecord { name: "LiveCodeBench", measures: "Live coding" },
    BenchmarkRecord { name: "HellaSwag", measures: "Commonsense reasoning" },
    BenchmarkRecord { name: "ARC-Challenge", measures: "Science reasoning" },
    BenchmarkRecord { name: "BIG-Bench Hard", measures: "Diverse reasoning" },
    BenchmarkRecord { name: "DROP", measures: "Reading comprehension and arithmetic" },
    BenchmarkRecord { name: "MGSM", measures: "Multilingual math" },
];
