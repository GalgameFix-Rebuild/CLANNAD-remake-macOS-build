use serde::Deserialize;
#[derive(Deserialize)]
pub struct Route {
    pub after: bool,
    pub name: String,
    pub ink: [u8; 3],
    pub rank: i32,
    pub nodes: Vec<usize>,
    pub spans: Vec<(usize, usize)>,
}
