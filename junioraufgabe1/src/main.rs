use std::{
    f64::consts::{PI, TAU},
    fs::File,
    io::{BufRead, BufReader, Lines},
    time::Instant,
};

use itertools::Itertools;
use ordered_float::OrderedFloat;
use svg::{
    Document,
    node::element::{Circle, Line, Path, path::Data},
};

fn main() {
    let start = Instant::now();
    let inputs = String::from_utf8(
        std::process::Command::new("ls")
            .arg("input")
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();

    for filename in inputs.lines() {
        // read file
        let (r, toppings) = read_file(&format!("input/{filename}"));

        // solve
        print!("{filename}: ");
        let slopes = solve(toppings.clone());

        // make and save svg
        let doc = visualize(r, toppings, slopes);
        svg::save(format!("output/{filename}.svg"), &doc).unwrap();
    }
    println!("Gesamtlaufzeit: {:?}", start.elapsed());
}

pub fn solve(toppings: [Vec<Vec<[f64; 2]>>; 2]) -> Vec<(f64, bool)> {
    let [[start_1, end_1], [start_2, end_2]] = toppings.map(process_topping);
    // try the 4 candidates
    let mut res = Vec::new();
    let mut solved = false;
    for candidate in [start_1, end_1, start_2, end_2] {
        let (alpha, beta) = if candidate < 0.0 {
            (candidate, candidate + PI)
        } else {
            (candidate - PI, candidate)
        };
        if contains_interval(alpha, beta, start_1, end_1)
            && contains_interval(beta, alpha, start_2, end_2)
            || contains_interval(alpha, beta, start_2, end_2)
                && contains_interval(beta, alpha, start_1, end_1)
        {
            if !solved {
                println!("y = tan({:.2}°)x (= {:.2}x)", beta.to_degrees(), beta.tan());
            }
            solved = true;
            res.push((beta.tan(), true));
        } else {
            res.push((beta.tan(), false));
        }
    }
    if !solved {
        println!("-");
    }
    res
}

fn process_topping(topping: Vec<Vec<[f64; 2]>>) -> [f64; 2] {
    let angles = topping
        .into_iter()
        .flatten()
        // filter out (0|0)
        .filter(|&[x, y]| x != 0.0 || y != 0.0)
        .map(|[x, y]| y.atan2(x))
        .sorted_by_key(|&a| OrderedFloat(a))
        .collect_vec();
    let n = angles.len();

    // find biggest gap
    let i_gap = (0..n)
        .max_by_key(|&i| {
            OrderedFloat(if i == n - 1 {
                angles[0] - angles[n - 1] + TAU
            } else {
                angles[i + 1] - angles[i]
            })
        })
        .unwrap();
    [angles[(i_gap + 1) % n], angles[i_gap]]
}

// --- angle interval functions ---
fn interval_len(start: f64, end: f64) -> f64 {
    if start <= end {
        end - start
    } else {
        end - start + TAU
    }
}
fn contains_angle(start: f64, end: f64, x: f64) -> bool {
    if start <= end {
        start <= x && x <= end
    } else {
        start <= x && x <= PI || -PI <= x && x <= end
    }
}
fn contains_interval(start_outer: f64, end_outer: f64, start_inner: f64, end_inner: f64) -> bool {
    interval_len(start_inner, end_inner) <= interval_len(start_outer, end_outer)
        && contains_angle(start_outer, end_outer, start_inner)
        && contains_angle(start_outer, end_outer, end_inner)
}

// ----- file stuff, not important for the algorithm -----
fn read_file(filename: &str) -> (f64, [Vec<Vec<[f64; 2]>>; 2]) {
    let f = File::open(filename).unwrap();
    let br = BufReader::new(f);
    let mut it = br.lines();

    let r = it.next().unwrap().unwrap().parse::<f64>().unwrap();

    let n = it.next().unwrap().unwrap().parse::<usize>().unwrap();
    let spinach = (0..n).map(|_| read_polygon(&mut it)).collect();

    let m = it.next().unwrap().unwrap().parse::<usize>().unwrap();
    let tuna = (0..m).map(|_| read_polygon(&mut it)).collect();

    (r, [spinach, tuna])
}

fn read_polygon(it: &mut Lines<BufReader<File>>) -> Vec<[f64; 2]> {
    it.next()
        .unwrap()
        .unwrap()
        .split_whitespace()
        .skip(1)
        .map(|s| s.parse::<f64>().unwrap())
        .fold((vec![], None), |(mut poly, x), y| match x {
            None => (poly, Some(y)),
            Some(x) => {
                poly.push([x, y]);
                (poly, None)
            }
        })
        .0
}

/// make svg
fn visualize(
    r: f64,
    [spinach, tuna]: [Vec<Vec<[f64; 2]>>; 2],
    slopes: Vec<(f64, bool)>,
) -> Document {
    fn to_data(ps: Vec<Vec<[f64; 2]>>) -> Data {
        let mut res = Data::new();
        for p in ps {
            res = res.move_to((p[0][0], -p[0][1]));
            for &[x, y] in &p[1..] {
                res = res.line_to((x, -y));
            }
            res = res.close()
        }
        res
    }

    let path_spinach = Path::new().set("fill", "red").set("d", to_data(spinach));
    let path_tuna = Path::new().set("fill", "blue").set("d", to_data(tuna));
    let center = Circle::new().set("cx", 0).set("cy", 0).set("r", r / 50.0);
    let circle = Circle::new()
        .set("cx", 0)
        .set("cy", 0)
        .set("r", r)
        .set("stroke", "black")
        .set("stroke-width", r / 20.0)
        .set("fill", "none");

    let mut doc = Document::new()
        .set("viewBox", (-r * 1.1, -r * 1.1, 2.2 * r, 2.2 * r))
        .add(path_spinach)
        .add(path_tuna)
        .add(circle)
        .add(center);

    for (mut m, v) in slopes {
        // vertical line
        m = m.clamp(-1e5, 1e5);

        let l = Line::new()
            .set("x1", -r)
            .set("y1", m * r)
            .set("x2", r)
            .set("y2", -m * r)
            .set("stroke", if v { "green" } else { "orange" })
            .set("stroke-width", r / 100.0);
        doc = doc.add(l);
    }
    doc
}
