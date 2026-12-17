//! Snapshot único e comparação por linhas para o checkpoint do projeto.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// Linha atual (base zero) à qual o indicador amarelo será associado.
    pub line: usize,
    pub removed: String,
    pub added: String,
}

pub fn changes(before: &str, after: &str) -> Vec<Change> {
    let old: Vec<&str> = before.lines().collect();
    let new: Vec<&str> = after.lines().collect();
    let rows = old.len();
    let cols = new.len();

    // Keep the dynamic-programming table bounded for very large source files.
    if rows.saturating_mul(cols) > 1_000_000 {
        return fallback_changes(&old, &new);
    }

    let mut lcs = vec![vec![0u32; cols + 1]; rows + 1];
    for i in (0..rows).rev() {
        for j in (0..cols).rev() {
            lcs[i][j] = if old[i] == new[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }

    let mut result = Vec::new();
    let (mut i, mut j) = (0, 0);
    let (mut removed, mut added) = (Vec::<String>::new(), Vec::<String>::new());
    let mut hunk_line = 0;
    while i < rows || j < cols {
        if i < rows && j < cols && old[i] == new[j] {
            append_hunk(&mut result, &mut removed, &mut added, hunk_line, j);
            i += 1;
            j += 1;
            hunk_line = j;
        } else if i < rows && (j == cols || lcs[i + 1][j] >= lcs[i][j + 1]) {
            if removed.is_empty() && added.is_empty() {
                hunk_line = j.min(new.len().saturating_sub(1));
            }
            removed.push(old[i].to_owned());
            i += 1;
        } else {
            if removed.is_empty() && added.is_empty() {
                hunk_line = j.min(new.len().saturating_sub(1));
            }
            added.push(new[j].to_owned());
            j += 1;
        }
    }
    append_hunk(&mut result, &mut removed, &mut added, hunk_line, new.len());
    result
}

fn append_hunk(
    out: &mut Vec<Change>,
    removed: &mut Vec<String>,
    added: &mut Vec<String>,
    start_line: usize,
    next_line: usize,
) {
    if removed.is_empty() && added.is_empty() {
        return;
    }
    let count = removed.len().max(added.len());
    for i in 0..count {
        out.push(Change {
            line: if added.is_empty() {
                start_line.saturating_sub(1)
            } else {
                (start_line + i).min(next_line.saturating_sub(1))
            },
            removed: removed.get(i).cloned().unwrap_or_default(),
            added: added.get(i).cloned().unwrap_or_default(),
        });
    }
    removed.clear();
    added.clear();
}

fn fallback_changes(old: &[&str], new: &[&str]) -> Vec<Change> {
    let mut result = Vec::new();
    for i in 0..old.len().max(new.len()) {
        if old.get(i) != new.get(i) {
            result.push(Change {
                line: i.min(new.len().saturating_sub(1)),
                removed: old.get(i).copied().unwrap_or_default().to_owned(),
                added: new.get(i).copied().unwrap_or_default().to_owned(),
            });
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::{changes, Change};

    #[test]
    fn identifies_changed_lines_and_additions() {
        assert_eq!(
            changes("one\ntwo\nthree\n", "one\nTWO\nthree\nfour\n"),
            vec![
                Change {
                    line: 1,
                    removed: "two".into(),
                    added: "TWO".into(),
                },
                Change {
                    line: 3,
                    removed: String::new(),
                    added: "four".into(),
                },
            ]
        );
    }
}
