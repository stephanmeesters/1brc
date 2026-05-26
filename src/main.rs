use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::env;
use itertools::Itertools;

#[derive(Debug)]
struct Record {
    name: String,
    total: f64,
    count: u64,
    min: f64,
    max: f64,
}

fn main() {
    let f = fs::File::open(if env::args().len() > 1 {"data/measurements-1000000000.txt"} else { "data/measurements-10000000.txt"}).unwrap();
    let mut reader = BufReader::with_capacity(1024 * 1024, f);

    let mut records: HashMap<usize, Record> = HashMap::new();

    let mut line = String::with_capacity(64);
    loop {
        line.clear();

        let nb = reader.read_line(&mut line).unwrap();
        if nb == 0 {
            break;
        }

        let ind = line.find(";").unwrap();
        let temp: f64 = line[ind+1..line.len()-1].parse().unwrap();
        let ss = &line[..ind];

        let mut keyhash = 0;
        for (count, i) in ss.chars().enumerate() {
            keyhash += (i as usize) * count;
        }

        if let Some(rr) = records.get_mut(&keyhash) {
            rr.total += temp;
            rr.count += 1;
            rr.max = rr.max.max(temp);
            rr.min = rr.min.min(temp);
        } else {
            let r = Record {
                name: ss.to_owned(),
                total: temp,
                count: 1,
                max: temp,
                min: temp,
            };
            records.insert(keyhash, r);
        }
    }

    let out = records.iter().sorted_by_key(|(_, r)| &(*r.name))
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
    .join("\n");
     fs::write("data/output.txt", out).unwrap();
}

