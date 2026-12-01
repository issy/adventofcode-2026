use std::fs;
use std::path::PathBuf;

fn get_test_input_path(day_number: u8) -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest_dir.parent().unwrap();
    workspace_root.join(format!("test_inputs/day_{}.txt", day_number))
}

pub fn require_test_input(day_number: u8) -> String {
    let path = get_test_input_path(day_number);
    fs::read_to_string(path.clone()).unwrap()
}
