//! Formatação estrutural leve: normaliza chaves e indentação sem reescrever código.

pub fn format(source: &str, indent_width: usize) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut output = String::with_capacity(source.len());
    let mut line = String::new();
    let mut depth = 0usize;
    let mut parens = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut block_comment = false;
    let mut blank_pending = false;
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        let next = chars.get(i + 1).copied();

        if let Some(q) = quote {
            line.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            i += 1;
            continue;
        }

        if block_comment {
            line.push(ch);
            if ch == '*' && next == Some('/') {
                line.push('/');
                block_comment = false;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }

        if ch == '/' && next == Some('/') {
            append_separator(&mut line);
            line.push_str("//");
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                line.push(chars[i]);
                i += 1;
            }
            write_line(&mut output, &mut line, depth, indent_width, &mut blank_pending);
            i += usize::from(i < chars.len());
            continue;
        }
        if ch == '/' && next == Some('*') {
            append_separator(&mut line);
            line.push_str("/*");
            block_comment = true;
            i += 2;
            continue;
        }
        if ch == '"' || ch == '`' || (ch == '\'' && has_char_literal_end(&chars, i)) {
            line.push(ch);
            quote = Some(ch);
            i += 1;
            continue;
        }

        match ch {
            '{' => {
                write_line(&mut output, &mut line, depth, indent_width, &mut blank_pending);
                emit_blank(&mut output, &mut blank_pending);
                write_indent(&mut output, depth, indent_width);
                output.push_str("{\n");
                depth += 1;
            }
            '}' => {
                write_line(&mut output, &mut line, depth, indent_width, &mut blank_pending);
                emit_blank(&mut output, &mut blank_pending);
                depth = depth.saturating_sub(1);
                write_indent(&mut output, depth, indent_width);
                output.push_str("}\n");
            }
            '(' | '[' => {
                parens += 1;
                line.push(ch);
            }
            ')' | ']' => {
                parens = (parens - 1).max(0);
                line.push(ch);
            }
            ';' => {
                line.push(ch);
                if parens == 0 {
                    write_line(&mut output, &mut line, depth, indent_width, &mut blank_pending);
                }
            }
            '\n' | '\r' => {
                if line.trim().is_empty() {
                    line.clear();
                    blank_pending = true;
                } else {
                    write_line(&mut output, &mut line, depth, indent_width, &mut blank_pending);
                }
            }
            c if c.is_whitespace() => append_separator(&mut line),
            _ => line.push(ch),
        }
        i += 1;
    }
    write_line(&mut output, &mut line, depth, indent_width, &mut blank_pending);
    while output.ends_with("\n\n") {
        output.pop();
    }
    if !output.is_empty() && !output.ends_with('\n') {
        output.push('\n');
    }
    output
}

fn has_char_literal_end(chars: &[char], start: usize) -> bool {
    let mut escaped = false;
    for ch in chars.iter().skip(start + 1).take(5) {
        if escaped {
            escaped = false;
        } else if *ch == '\\' {
            escaped = true;
        } else if *ch == '\'' {
            return true;
        } else if *ch == '\n' {
            return false;
        }
    }
    false
}

fn append_separator(line: &mut String) {
    if !line.is_empty() && !line.ends_with(char::is_whitespace) {
        line.push(' ');
    }
}

fn write_indent(output: &mut String, depth: usize, width: usize) {
    output.extend(std::iter::repeat_n(' ', depth.saturating_mul(width)));
}

fn write_line(
    output: &mut String,
    line: &mut String,
    depth: usize,
    width: usize,
    blank_pending: &mut bool,
) {
    let text = line.trim();
    if text.is_empty() {
        line.clear();
        return;
    }
    emit_blank(output, blank_pending);
    write_indent(output, depth, width);
    output.push_str(text);
    output.push('\n');
    line.clear();
}

fn emit_blank(output: &mut String, blank_pending: &mut bool) {
    if *blank_pending {
        if !output.is_empty() && !output.ends_with("\n\n") {
            output.push('\n');
        }
        *blank_pending = false;
    }
}

#[cfg(test)]
mod tests {
    use super::format;

    #[test]
    fn moves_braces_and_indents_nested_blocks() {
        let source = "int main(){if(){if(){work();}}}";
        assert_eq!(
            format(source, 4),
            "int main()\n{\n    if()\n    {\n        if()\n        {\n            work();\n        }\n    }\n}\n"
        );
    }

    #[test]
    fn ignores_braces_inside_strings_and_comments() {
        let source = "fn main(){ let x = \"}\"; // {\nwork();}";
        let result = format(source, 4);
        assert!(result.contains("let x = \"}\";"));
        assert!(result.contains("// {"));
        assert!(result.ends_with("}\n"));
    }

    #[test]
    fn preserves_one_blank_line_where_source_had_blank_lines() {
        let source = "int main(){\n \n\n}\n\n\nfor() {}";
        assert_eq!(
            format(source, 4),
            "int main()\n{\n\n}\n\nfor()\n{\n}\n"
        );
    }
}
