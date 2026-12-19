use std::{collections::BinaryHeap, io::Write};

use itertools::Itertools;
use ordered_float::OrderedFloat;

fn main() {
    let data = std::fs::read_dir("Flaggen_neu")
        .unwrap()
        .map(|x| x.unwrap().path())
        .map(|x| (load_flag(x.to_str().unwrap()), x.into_string().unwrap()))
        .collect::<Vec<(Vec<u8>, String)>>();

    print!("10 most similar overall [y/n]? ");
    std::io::stdout().flush().unwrap();
    let mut yn = String::new();
    std::io::stdin().read_line(&mut yn).unwrap();
    if yn.trim() == "y" {
        print_10_most_similar(data);
        return;
    } else if yn.trim() != "n" {
        println!("please type 'y' or 'n' next time.");
        return;
    }

    print!("Enter country: ");
    std::io::stdout().flush().unwrap();
    let mut country = String::new();
    std::io::stdin().read_line(&mut country).unwrap();
    let new = load_flag(&format!("Flaggen_neu/{}.png", country.trim()));
    print_5_most_similar(data, new);
}

fn print_5_most_similar(data: Vec<(Vec<u8>, String)>, new: Vec<u8>) {
    println!("Top 5 most similar Flags:");
    for (score, name) in data
        .iter()
        .map(|(x, s)| (OrderedFloat(distance_color(x, &new)), s))
        .sorted()
        .take(5)
    {
        println!("{name} ({score})");
    }
}

fn print_10_most_similar(data: Vec<(Vec<u8>, String)>) {
    let mut heap = BinaryHeap::new();

    for i in 0..data.len() {
        for j in i + 1..data.len() {
            let d = distance_color(&data[i].0, &data[j].0);
            heap.push((OrderedFloat(-d), &data[i].1, &data[j].1));
        }
    }

    println!("Top 10 most similar flags overall:");
    for _ in 0..10 {
        let (_, a, b) = heap.pop().unwrap();
        println!("{a} & {b}");
    }
}

fn load_flag(s: &str) -> Vec<u8> {
    image::open(s).unwrap().to_rgba8().into_raw()
}

/// compare two images based on the color distribution (9D-Vector)
fn distance_color(a: &[u8], b: &[u8]) -> f64 {
    assert_eq!(a.len(), b.len());
    distance_euclidean(&color_distribution(a), &color_distribution(b))
}

/// calculate the color distribution (9D-Vector)
fn color_distribution(a: &[u8]) -> [f64; COLORS.len()] {
    let mut colors = [0; COLORS.len()];
    let mut transparent = 0;
    for p in a.as_chunks::<4>().0 {
        if p[3] == 0 {
            transparent += 1;
        } else {
            colors[classify_pixel([p[0], p[1], p[2]])] += 1;
        }
    }
    colors.map(|x| x as f64 / (a.len() / 4 - transparent) as f64)
}

/// our predefined colors
const COLORS: [[u8; 3]; 9] = [
    [0, 0, 0],       // black
    [255, 255, 255], // white
    [255, 0, 0],     // red
    [0, 255, 0],     // green
    [0, 120, 0],     // dark green
    [0, 0, 255],     // blue
    [0, 0, 120],     // dark blue
    [255, 255, 0],   // yellow
    [255, 145, 0],   // orange
];

/// map pixel color -> category (broad color)
fn classify_pixel(color: [u8; 3]) -> usize {
    (0..COLORS.len())
        .min_by_key(|&i| {
            OrderedFloat(distance_euclidean(
                &u8_to_f64_vec(&COLORS[i]),
                &u8_to_f64_vec(&color),
            ))
        })
        .unwrap()
}

fn u8_to_f64_vec(xs: &[u8]) -> Vec<f64> {
    xs.iter().map(|&x| x as f64).collect()
}

/// compare two images based on the RGB-Distribution (3D-Vector)
#[allow(dead_code)]
fn distance_rgb(a: &[u8], b: &[u8]) -> f64 {
    distance_euclidean(&color_distribution_rgb(a), &color_distribution_rgb(b))
}

/// old function, get RGB-Distribution (3D-Vector)
fn color_distribution_rgb(a: &[u8]) -> [f64; 3] {
    let pixels = a.len() / 4;
    let mut colors = [0_usize; 3];
    let mut transparent_count = 0;
    for p in a.as_chunks::<4>().0 {
        if p[3] == 0 {
            transparent_count += 1;
        } else {
            colors[0] += p[0] as usize;
            colors[1] += p[1] as usize;
            colors[2] += p[2] as usize;
        }
    }
    colors.map(|x| x as f64 / (pixels - transparent_count) as f64 / 255.0)
}

// -- distance metrics ---
fn distance_euclidean(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x - y) * (x - y))
        .sum::<f64>()
        .sqrt()
}
fn distance_manhattan(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b.iter()).map(|(x, y)| (x - y).abs()).sum()
}
fn distance_cosine(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    1.0 - a.iter().zip(b.iter()).map(|(&x, &y)| x * y).sum::<f64>()
        / a.iter().map(|&x| x * x).sum::<f64>().sqrt()
        / b.iter().map(|&x| x * x).sum::<f64>().sqrt()
}
