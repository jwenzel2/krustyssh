/// UI-layer data types that replace the former Slint-generated structs.

#[derive(Debug, Clone)]
pub struct ConnectionItem {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub index: i32,
}

#[derive(Debug, Clone)]
pub struct SftpFileItem {
    pub name: String,
    pub is_dir: bool,
    pub size: String,
    pub icon: String,
}

#[derive(Debug, Clone)]
pub struct TabItem {
    pub id: String,
    pub title: String,
    pub is_terminal: bool,
    pub index: i32,
}

#[derive(Debug, Clone)]
pub struct KeyItem {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub index: i32,
}

#[derive(Debug, Clone)]
pub struct TunnelItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub enabled: bool,
}
