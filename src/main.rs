use itertools::Itertools;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader};

#[cfg(feature = "line-profile")]
#[derive(Default)]
struct LineProfiler {
    lines: HashMap<u32, LineStat>,
}

#[cfg(feature = "line-profile")]
#[derive(Default)]
struct LineStat {
    total_ns: u128,
    count: u64,
}

#[cfg(feature = "line-profile")]
impl LineProfiler {
    fn add(&mut self, line: u32, ns: u128) {
        let stat = self.lines.entry(line).or_default();
        stat.total_ns += ns;
        stat.count += 1;
    }

    fn print_report(&self) {
        let source = include_str!("main.rs").lines().collect::<Vec<_>>();
        eprintln!(
            "{:>5} {:>12} {:>14} {:>14}  source",
            "line", "calls", "total ms", "avg ns"
        );
        eprintln!("{}", "-".repeat(80));
        for (line, stat) in self.lines.iter().sorted_by_key(|(line, _)| **line) {
            let source_line = source
                .get((*line as usize).saturating_sub(1))
                .copied()
                .unwrap_or("");
            eprintln!(
                "{:>5} {:>12} {:>14.3} {:>14.1}  {}",
                line,
                stat.count,
                stat.total_ns as f64 / 1_000_000.0,
                stat.total_ns as f64 / stat.count as f64,
                source_line.trim()
            );
        }
    }
}

#[cfg(feature = "line-profile")]
macro_rules! profile_line {
    ($profiler:expr, $body:block) => {{
        let start = std::time::Instant::now();
        let result = $body;
        $profiler.add(line!(), start.elapsed().as_nanos());
        result
    }};
}

#[cfg(not(feature = "line-profile"))]
macro_rules! profile_line {
    ($profiler:expr, $body:block) => {{ $body }};
}

#[derive(Debug)]
struct Record {
    name: String,
    total: f64,
    count: u64,
    min: f64,
    max: f64,
}

fn main() {
    #[cfg(feature = "line-profile")]
    let mut profiler = LineProfiler::default();
    #[cfg(not(feature = "line-profile"))]
    #[allow(unused_variables, unused_mut)]
    let mut profiler = ();

    let f = fs::File::open(if env::args().len() > 1 {
        "data/measurements-1000000000.txt"
    } else {
        "data/measurements-10000000.txt"
    })
    .unwrap();
    let mut reader = BufReader::with_capacity(1024 * 1024, f);

    let mut records: HashMap<usize, Record> = HashMap::new();

    let mut line = String::with_capacity(64);
    loop {
        line.clear();

        let nb = profile_line!(profiler, { reader.read_line(&mut line).unwrap() });
        if nb == 0 {
            break;
        }

        let ind = profile_line!(profiler, { line.find(";").unwrap() });
        let temp: f64 = profile_line!(profiler, { line[ind + 1..line.len() - 1].parse().unwrap() });
        let ss = profile_line!(profiler, { &line[..ind] });

        let mut keyhash = profile_line!(profiler, { 0 });
        for (count, i) in ss.chars().enumerate() {
            profile_line!(profiler, { keyhash += (i as usize) * count });
        }

        if let Some(rr) = profile_line!(profiler, { records.get_mut(&keyhash) }) {
            profile_line!(profiler, { rr.total += temp });
            profile_line!(profiler, { rr.count += 1 });
            profile_line!(profiler, { rr.max = rr.max.max(temp) });
            profile_line!(profiler, { rr.min = rr.min.min(temp) });
        } else {
            let r = profile_line!(profiler, {
                Record {
                    name: ss.to_owned(),
                    total: temp,
                    count: 1,
                    max: temp,
                    min: temp,
                }
            });
            profile_line!(profiler, { records.insert(keyhash, r) });
        }
    }

    let out = profile_line!(profiler, {
        records
            .iter()
            .sorted_by_key(|(_, r)| &(*r.name))
            .map(|(_, record)| {
                format!(
                    "{};{:.1};{:.1};{:.1}",
                    record.name,
                    record.total / (record.count as f64),
                    record.min,
                    record.max
                )
            })
            .collect::<Vec<String>>()
            .join("\n")
    });
    profile_line!(profiler, { fs::write("data/output.txt", out).unwrap() });

    #[cfg(feature = "line-profile")]
    profiler.print_report();
}
