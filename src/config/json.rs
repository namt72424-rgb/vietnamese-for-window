use crate::config::schema::AppConfig;

impl AppConfig {
    pub fn to_json_string(&self) -> String {
        let ini_payload = self.to_ini_string();
        let mut out = String::with_capacity(ini_payload.len() + 256);
        out.push_str("{\n");
        out.push_str("  \"app\": \"Vietnamese for Window\",\n");
        out.push_str("  \"version\": \"2.0.0\",\n");
        out.push_str(&format!(
            "  \"input_method\": \"{}\",\n",
            json_escape(self.input_method.as_key())
        ));
        out.push_str(&format!(
            "  \"charset\": \"{}\",\n",
            json_escape(self.charset.as_key())
        ));
        out.push_str(&format!("  \"macro_count\": {},\n", self.macros.len()));
        out.push_str(&format!(
            "  \"profile_payload\": \"{}\"\n",
            json_escape(&ini_payload)
        ));
        out.push_str("}\n");
        out
    }

    pub fn from_json_str(json: &str) -> Result<Self, String> {
        let trimmed = json.trim();
        if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
            return Err("Invalid JSON object delimiters".to_string());
        }
        let payload = extract_json_string_field(trimmed, "profile_payload")
            .ok_or_else(|| "Missing profile_payload in JSON backup".to_string())?;
        Ok(Self::from_ini_str(&payload))
    }
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

fn extract_json_string_field(json: &str, field: &str) -> Option<String> {
    let needle = format!("\"{}\"", field);
    let pos = json.find(&needle)?;
    let after_key = &json[pos + needle.len()..];
    let colon_pos = after_key.find(':')?;
    let after_colon = after_key[colon_pos + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = after_colon[1..].chars();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            return Some(out);
        }
        if ch == '\\' {
            match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' => {
                    let mut hex = String::with_capacity(4);
                    for _ in 0..4 {
                        hex.push(chars.next()?);
                    }
                    if let Ok(code) = u32::from_str_radix(&hex, 16) {
                        if let Some(decoded) = char::from_u32(code) {
                            out.push(decoded);
                        }
                    }
                }
                other => out.push(other),
            }
        } else {
            out.push(ch);
        }
    }
    None
}
