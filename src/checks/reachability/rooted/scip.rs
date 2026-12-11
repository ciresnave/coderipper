// SPDX-License-Identifier: MIT OR Apache-2.0
//! The part of a SCIP index (<https://github.com/sourcegraph/scip>) the rooted analysis reads: each document's path and its
//! occurrences. A small protobuf wire reader, so no protobuf dependency; every field not named here is skipped.

/// One occurrence of a symbol in a document. Lines are zero-based.
#[derive(Debug)]
pub(super) struct Occurrence {
    pub line: u32,
    pub symbol: String,
    /// The `Definition` bit of `symbol_roles`.
    pub definition: bool,
    /// `(first line, last line)` of `enclosing_range`: on a definition, the whole item.
    pub enclosing: Option<(u32, u32)>,
}

#[derive(Debug, Clone)]
pub(super) struct Document {
    /// Relative to the indexed workspace root, with `/` separators.
    pub path: String,
    pub occurrences: std::sync::Arc<[Occurrence]>,
}

struct Reader<'a>(&'a [u8]);

enum Value<'a> {
    Int(u64),
    Bytes(&'a [u8]),
    Skipped,
}

impl<'a> Reader<'a> {
    fn varint(&mut self) -> anyhow::Result<u64> {
        let mut out = 0u64;
        for shift in (0..64).step_by(7) {
            let (&byte, rest) = self
                .0
                .split_first()
                .ok_or_else(|| anyhow::anyhow!("truncated"))?;
            self.0 = rest;
            out |= u64::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                return Ok(out);
            }
        }
        anyhow::bail!("varint too long")
    }

    fn take(&mut self, n: u64) -> anyhow::Result<&'a [u8]> {
        let n = usize::try_from(n)?;
        anyhow::ensure!(n <= self.0.len(), "truncated");
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(head)
    }

    /// The next `(field number, value)`, or `None` at the end of the message.
    fn field(&mut self) -> anyhow::Result<Option<(u64, Value<'a>)>> {
        if self.0.is_empty() {
            return Ok(None);
        }
        let key = self.varint()?;
        let value = match key & 7 {
            0 => Value::Int(self.varint()?),
            1 => {
                self.take(8)?;
                Value::Skipped
            }
            2 => {
                let n = self.varint()?;
                Value::Bytes(self.take(n)?)
            }
            5 => {
                self.take(4)?;
                Value::Skipped
            }
            other => anyhow::bail!("wire type {other}"),
        };
        Ok(Some((key >> 3, value)))
    }
}

fn packed(bytes: &[u8]) -> anyhow::Result<Vec<u32>> {
    let mut r = Reader(bytes);
    let mut out = Vec::new();
    while !r.0.is_empty() {
        out.push(u32::try_from(r.varint()?)?);
    }
    Ok(out)
}

fn occurrence(bytes: &[u8]) -> anyhow::Result<Option<Occurrence>> {
    let mut r = Reader(bytes);
    let (mut range, mut enclosing) = (Vec::new(), Vec::new());
    let (mut symbol, mut roles) = (String::new(), 0);
    while let Some((number, value)) = r.field()? {
        match (number, value) {
            (1, Value::Bytes(b)) => range = packed(b)?,
            (2, Value::Bytes(b)) => symbol = std::str::from_utf8(b)?.to_string(),
            (3, Value::Int(v)) => roles = v,
            (7, Value::Bytes(b)) => enclosing = packed(b)?,
            _ => {}
        }
    }
    // a `local` symbol names nothing outside its function, so it is never an edge
    if symbol.is_empty() || symbol.starts_with("local ") || range.len() < 3 {
        return Ok(None);
    }
    // three integers: a range on one line (`line, start, end`); four: `line, start, end line, end`
    let enclosing = match enclosing.as_slice() {
        [line, _, _] => Some((*line, *line)),
        [first, _, last, _] => Some((*first, *last)),
        _ => None,
    };
    Ok(Some(Occurrence {
        line: range[0],
        symbol,
        definition: roles & 1 != 0,
        enclosing,
    }))
}

fn document(bytes: &[u8]) -> anyhow::Result<Document> {
    let mut r = Reader(bytes);
    let (mut path, mut occurrences) = (String::new(), Vec::new());
    while let Some((number, value)) = r.field()? {
        match (number, value) {
            (1, Value::Bytes(b)) => path = std::str::from_utf8(b)?.replace('\\', "/"),
            (2, Value::Bytes(b)) => occurrences.extend(self::occurrence(b)?),
            _ => {}
        }
    }
    Ok(Document {
        path,
        occurrences: occurrences.into(),
    })
}

/// The documents of the index in `bytes`.
pub(super) fn parse(bytes: &[u8]) -> anyhow::Result<Vec<Document>> {
    let mut r = Reader(bytes);
    let mut docs = Vec::new();
    while let Some((number, value)) = r.field()? {
        if let (2, Value::Bytes(b)) = (number, value) {
            docs.push(document(b)?);
        }
    }
    Ok(docs)
}
