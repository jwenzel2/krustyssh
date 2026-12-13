/// Plain data types shared by the UI helper modules.

#[derive(Debug, Clone)]
pub struct ConnectionItem {
    pub name: String,
    pub subtitle: String,
    pub index: i32,
}

#[derive(Debug, Clone)]
pub struct KeyItem {
    pub subtitle: String,
}
