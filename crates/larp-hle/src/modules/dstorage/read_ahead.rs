//! Bounded, read-only sequential read-ahead for an explicitly selected HDD.
//! Only archive source reads use it. File generation prevents reuse after close/reopen.
//! Extra bytes never turn an otherwise successful title request into a failure.

const AHEAD: usize = 128 * 1024;
const MAX_REQUEST: usize = 128 * 1024;

#[derive(Default)]
pub(super) struct Reader {
    last: Option<(u64, u64)>,
    window: Option<(u64, u64, Vec<u8>)>,
    hits: u64,
    requested: u64,
    prefetched: u64,
}

impl Reader {
    pub(super) fn read<E>(
        &mut self,
        generation: u64,
        length: Option<u64>,
        offset: u64,
        out: &mut [u8],
        mut physical: impl FnMut(&mut [u8], u64) -> Result<(), (usize, E)>,
    ) -> Result<(), (usize, E)> {
        if out.is_empty() {
            return Ok(());
        }
        let Some(end) = offset.checked_add(out.len() as u64) else {
            return physical(out, offset);
        };
        self.requested = self.requested.saturating_add(1);
        let adjacent = self.last == Some((generation, offset));
        self.last = Some((generation, end));

        if let Some((id, start, bytes)) = self.window.as_ref()
            && *id == generation
            && let Some(relative) = offset.checked_sub(*start).and_then(|v| usize::try_from(v).ok())
            && let Some(stop) = relative.checked_add(out.len())
            && let Some(cached) = bytes.get(relative..stop)
        {
            out.copy_from_slice(cached);
            self.hits = self.hits.saturating_add(1);
            return Ok(());
        }

        let extra = if adjacent && out.len() <= MAX_REQUEST {
            length.map_or(0, |n| n.saturating_sub(end).min(AHEAD as u64) as usize)
        } else {
            0
        };

        if extra == 0 {
            let result = physical(out, offset);
            if result.is_err() {
                self.last = None;
                self.window = None;
            }
            return result;
        }

        let wanted = out.len();
        let mut bytes = vec![0; wanted + extra];
        let result = physical(&mut bytes, offset);
        let valid = match &result {
            Ok(()) => bytes.len(),
            Err((done, _)) => (*done).min(bytes.len()),
        };
        let prefix = valid.min(wanted);
        out[..prefix].copy_from_slice(&bytes[..prefix]);
        if valid < wanted {
            self.last = None;
            self.window = None;
            return result.map_err(|(done, error)| (done.min(wanted), error));
        }
        // The requested data was read. Ignore an error in speculative bytes.
        bytes.truncate(valid);
        let tail = bytes.split_off(wanted);
        self.prefetched = self.prefetched.saturating_add(tail.len() as u64);
        self.window = (!tail.is_empty()).then_some((generation, end, tail));
        Ok(())
    }

    pub(super) fn counters(&self) -> (u64, u64, u64) {
        (self.requested, self.hits, self.prefetched)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(out: &mut [u8], offset: u64) -> Result<(), (usize, ())> {
        for (i, b) in out.iter_mut().enumerate() {
            *b = (offset + i as u64) as u8;
        }
        Ok(())
    }

    #[test]
    fn sequential_access_prefetches_and_next_read_hits() {
        let mut reader = Reader::default();
        let mut bytes = [0; 8];
        reader.read(1, Some(1024), 0, &mut bytes, source).unwrap();
        assert_eq!(reader.counters(), (1, 0, 0));
        reader.read(1, Some(1024), 8, &mut bytes, source).unwrap();
        assert_eq!(reader.counters(), (2, 0, 1008));
        reader.read(1, Some(1024), 16, &mut bytes, |_, _| -> Result<(), (usize, ())> { panic!("cache hit should not read") }).unwrap();
        assert_eq!(bytes, [16,17,18,19,20,21,22,23]);
        assert_eq!(reader.counters(), (3, 1, 1008));
        // Different open: never use old bytes even with the same offsets.
        reader.read(2, Some(1024), 16, &mut bytes, |out, _| { out.fill(42); Ok::<_, (usize, ())>(()) }).unwrap();
        assert_eq!(bytes, [42; 8]);
        assert_eq!(reader.counters().1, 1);
    }

    #[test]
    fn failures_in_speculative_tail_are_not_title_failures() {
        let mut reader = Reader::default();
        let mut bytes = [0; 8];
        reader.read(1, Some(32), 0, &mut bytes, source).unwrap();
        reader.read(1, Some(32), 8, &mut bytes, |out, off| {
            source(&mut out[..10], off)?;
            Err((10, ()))
        }).unwrap();
        assert_eq!(bytes, [8,9,10,11,12,13,14,15]);
        assert_eq!(reader.counters(), (2, 0, 2));
    }

    #[test]
    fn real_short_read_preserves_prefix_and_error() {
        let mut reader = Reader::default();
        let mut bytes = [0; 8];
        reader.read(1, Some(32), 0, &mut bytes, source).unwrap();
        bytes.fill(99);
        assert_eq!(reader.read(1, Some(32), 8, &mut bytes, |out, off| {
            source(&mut out[..3], off).unwrap();
            Err((3, "I/O"))
        }), Err((3, "I/O")));
        assert_eq!(bytes, [8,9,10,99,99,99,99,99]);
    }

    #[test]
    fn random_access_and_unknown_size_do_not_prefetch() {
        let mut reader = Reader::default();
        let mut bytes = [0; 8];
        for (length, offset) in [(Some(1024), 0), (Some(1024), 128), (None, 136), (Some(152), 144)] {
            reader.read(1, length, offset, &mut bytes, |out, off| {
                assert_eq!(out.len(), 8);
                source(out, off)
            }).unwrap();
        }
        assert_eq!(reader.counters(), (4, 0, 0));
    }
}
