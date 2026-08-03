use std::{
    io,
    path::{Path, PathBuf},
};

use proc_macro::Span;

pub fn get_files_from_dir(path: &Path) -> io::Result<Vec<PathBuf>> {
    let dir = path.read_dir()?;

    Ok(dir
        .into_iter()
        .filter_map(|p| {
            let ent = p.ok()?;

            Some(ent.path())
        })
        .collect())
}

pub fn get_dir_path(base_path: &str) -> Option<PathBuf> {
    let call_file = Span::call_site().local_file()?;
    let call_path = Path::new(&call_file).parent()?;

    let mut path_b = PathBuf::new();
    path_b.push(call_path);
    path_b.push(base_path);
    Some(path_b)
}
