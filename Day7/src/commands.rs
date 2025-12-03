#[derive(Debug)]
pub struct Folder {
    pub folder_size: u32,
    pub files: Vec<File>,
    pub parent: Option<Box<Folder>>,
    pub children: Vec<Box<Folder>>,
    pub name: Option<String>,
}

#[derive(Debug)]
pub struct File {
    pub name: String,
    pub size: u32,
}

impl Folder {
    pub fn new(parent_folder: Option<Box<Folder>>) -> Self {
        return Folder {
            folder_size: 0,
            files: vec![],
            parent: parent_folder,
            children: vec![],
            name: None,
        };
    }
    pub fn add_folder_size(&mut self, new_folder_size: u32) {
        // println!("{}", self.folder_size);
        self.folder_size = self.folder_size + new_folder_size;
    }
}

