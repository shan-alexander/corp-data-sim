use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use arrow_array::{ArrayRef, Int64Array, RecordBatch, StringArray};
use arrow_schema::{DataType, Field, Schema};
use parquet::arrow::ArrowWriter;

use crate::error::WriteError;

enum Kind {
    Text,
    Num,
}

/// A Parquet file written in row-group batches.
pub struct TableOut {
    relative: String,
    writer: ArrowWriter<File>,
    schema: SchemaRef,
    kinds: Vec<Kind>,
    text: Vec<Vec<Option<String>>>,
    nums: Vec<Vec<i64>>,
    text_i: usize,
    num_i: usize,
    buffered: usize,
    rows: usize,
}

type SchemaRef = Arc<Schema>;

impl TableOut {
    pub fn open(dir: &Path, relative: &str, columns: &[(&str, bool)]) -> Result<Self, WriteError> {
        let path = join_relative(dir, relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut fields = Vec::with_capacity(columns.len());
        let mut kinds = Vec::with_capacity(columns.len());
        let mut text = Vec::new();
        let mut nums = Vec::new();
        for (name, is_text) in columns {
            if *is_text {
                fields.push(Field::new(*name, DataType::Utf8, true));
                kinds.push(Kind::Text);
                text.push(Vec::new());
            } else {
                fields.push(Field::new(*name, DataType::Int64, false));
                kinds.push(Kind::Num);
                nums.push(Vec::new());
            }
        }
        let schema: SchemaRef = Arc::new(Schema::new(fields));
        let writer = ArrowWriter::try_new(File::create(path)?, schema.clone(), None)?;
        Ok(Self {
            relative: relative.to_string(),
            writer,
            schema,
            kinds,
            text,
            nums,
            text_i: 0,
            num_i: 0,
            buffered: 0,
            rows: 0,
        })
    }

    pub fn text(&mut self, value: impl Into<String>) {
        let slot = self.text_i;
        self.text_i += 1;
        self.text[slot].push(Some(value.into()));
    }

    pub fn none(&mut self) {
        let slot = self.text_i;
        self.text_i += 1;
        self.text[slot].push(None);
    }

    pub fn maybe(&mut self, value: Option<String>) {
        match value {
            Some(value) => self.text(value),
            None => self.none(),
        }
    }

    pub fn num(&mut self, value: i64) {
        let slot = self.num_i;
        self.num_i += 1;
        self.nums[slot].push(value);
    }

    pub fn end_row(&mut self) -> Result<(), WriteError> {
        if self.text_i != self.text.len() || self.num_i != self.nums.len() {
            return Err(WriteError::Message(format!(
                "incomplete row for {} (text {}/{}, num {}/{})",
                self.relative,
                self.text_i,
                self.text.len(),
                self.num_i,
                self.nums.len()
            )));
        }
        self.text_i = 0;
        self.num_i = 0;
        self.buffered += 1;
        self.rows += 1;
        if self.buffered >= 8192 {
            self.flush()?;
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<(String, usize), WriteError> {
        self.flush()?;
        if self.rows == 0 {
            let batch = RecordBatch::new_empty(self.schema.clone());
            self.writer.write(&batch)?;
        }
        self.writer.close()?;
        Ok((self.relative, self.rows))
    }

    fn flush(&mut self) -> Result<(), WriteError> {
        if self.buffered == 0 {
            return Ok(());
        }
        let mut text_i = 0;
        let mut num_i = 0;
        let mut columns: Vec<ArrayRef> = Vec::with_capacity(self.kinds.len());
        for kind in &self.kinds {
            match kind {
                Kind::Text => {
                    let values = std::mem::take(&mut self.text[text_i]);
                    columns.push(Arc::new(StringArray::from(values)));
                    text_i += 1;
                }
                Kind::Num => {
                    let values = std::mem::take(&mut self.nums[num_i]);
                    columns.push(Arc::new(Int64Array::from(values)));
                    num_i += 1;
                }
            }
        }
        let batch = RecordBatch::try_new(self.schema.clone(), columns)?;
        self.writer.write(&batch)?;
        self.buffered = 0;
        Ok(())
    }
}

pub fn join_relative(dir: &Path, relative: &str) -> PathBuf {
    relative
        .split('/')
        .fold(dir.to_path_buf(), |path, part| path.join(part))
}
