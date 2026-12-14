/// Line starts for a single UTF-8 source snapshot. All positions are zero based.
#[derive(Clone, Debug)]
pub struct LineIndex {
    starts: Vec<usize>,
}

impl LineIndex {
    pub fn new(source: &str) -> Self {
        Self {
            starts: std::iter::once(0)
                .chain(source.match_indices('\n').map(|(offset, _)| offset + 1))
                .collect(),
        }
    }

    pub fn line_start(&self, offset: usize) -> usize {
        self.starts[self.starts.partition_point(|&start| start <= offset) - 1]
    }

    fn prefix<'source>(&self, source: &'source str, offset: usize) -> (usize, &'source str) {
        let offset = source.floor_char_boundary(offset.min(source.len()));
        let line = self.starts.partition_point(|&start| start <= offset) - 1;
        let prefix = &source[self.starts[line]..offset];
        let prefix = if source[offset..].starts_with('\n') {
            prefix.strip_suffix('\r').unwrap_or(prefix)
        } else {
            prefix
        };
        (line, prefix)
    }

    pub fn scalar_position(&self, source: &str, offset: usize) -> (usize, usize) {
        let (line, prefix) = self.prefix(source, offset);
        (line, prefix.chars().count())
    }

    pub fn utf16_position(&self, source: &str, offset: usize) -> (usize, usize) {
        let (line, prefix) = self.prefix(source, offset);
        (line, prefix.encode_utf16().count())
    }

    pub fn utf16_offset(
        &self,
        source: &str,
        line: usize,
        column: usize,
        strict: bool,
    ) -> Result<usize, &'static str> {
        let Some(&start) = self.starts.get(line) else {
            return if strict {
                Err("edit line is out of bounds")
            } else {
                Ok(source.len())
            };
        };
        let mut units = 0;
        let mut offset = start;
        for ch in source[start..].chars() {
            if units >= column || ch == '\n' || (ch == '\r' && source[offset..].starts_with("\r\n"))
            {
                break;
            }
            units += ch.len_utf16();
            offset += ch.len_utf8();
        }
        if strict && units > column {
            return Err("edit splits a UTF-16 surrogate pair");
        }
        if strict && units < column {
            return Err("edit character is out of bounds");
        }
        Ok(offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_columns_and_crlf_round_trip() {
        let source = "中文😀\r\nhello\n";
        let lines = LineIndex::new(source);
        assert_eq!(lines.scalar_position(source, 10), (0, 3));
        assert_eq!(lines.utf16_position(source, 11), (0, 4));
        assert!(lines.utf16_offset(source, 0, 3, true).is_err());
        for offset in
            (0..=source.len()).filter(|&offset| source.is_char_boundary(offset) && offset != 11)
        {
            let (line, column) = lines.utf16_position(source, offset);
            assert_eq!(lines.utf16_offset(source, line, column, true), Ok(offset));
        }
    }
}
