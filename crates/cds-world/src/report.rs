/// One Parquet file written into a run directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenTable {
    pub relative_path: String,
    pub rows: usize,
}
