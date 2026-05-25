use std::collections::BTreeMap;
use std::fs;

#[derive(Debug)]
struct Record {
    total: f64,
    count: u64,
    min: f64,
    max: f64,
}

fn main() {
    let f = fs::read_to_string("data/measurements-1000000000.txt").unwrap();

    let mut records: BTreeMap<String, Record> = BTreeMap::new();

    for row in f.split("\n") {
        let s: Vec<&str> = row.split(";").collect();
        if s.len() < 2 {
            break;
        }
        let temp: f64 = s[1].parse().expect("cant parse temp");

        if let Some(rr) = records.get_mut(s[0]) {
            rr.total += temp;
            rr.count += 1;
            rr.max = rr.max.max(temp);
            rr.min = rr.min.min(temp);
        } else {
            let r = Record {
                total: temp,
                count: 1,
                max: temp,
                min: temp,
            };
            records.insert(s[0].to_owned(), r);
        }
    }

    let out = records
        .iter()
        .map(|(name, record)| {
            format!(
                "{};{:.1};{:.1};{:.1}",
                name,
                record.total / (record.count as f64),
                record.min,
                record.max
            )
        })
        .collect::<Vec<String>>()
        .join("\n");
    fs::write("data/output.txt", out).unwrap();
}
