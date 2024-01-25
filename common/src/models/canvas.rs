use serde::{Deserialize, Serialize};

pub type Color = String;

#[derive(Serialize, Deserialize, Clone)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Path {
    pub path: Vec<Point>,
    // brush color
    pub style: String,
    // brush size
    pub size: f64,
}
