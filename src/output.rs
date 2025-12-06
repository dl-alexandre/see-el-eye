use crate::schema::{IntrospectionStatus, ProjectMetadata};
use serde::Serialize;
use serde_json::Value;
use std::fmt;

/// Output formatting options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormatter {
    Pretty,
    Json,
}

impl OutputFormatter {
    /// Format output based on the selected formatter
    pub fn format<T: Serialize>(&self, data: &T) -> Result<String, serde_json::Error> {
        match self {
            OutputFormatter::Json => serde_json::to_string(data),
            OutputFormatter::Pretty => {
                if let Ok(metadata) = serde_json::from_value::<ProjectMetadata>(serde_json::to_value(data)?) {
                    Ok(Self::format_text(&metadata))
                } else {
                    serde_json::to_string_pretty(data)
                }
            }
        }
    }

    fn format_text(metadata: &ProjectMetadata) -> String {
        let mut output = String::new();
        
        output.push_str(&format!("Project: {}\n", metadata.path.display()));
        output.push_str(&format!("Detected: {}\n\n", metadata.detected_at));
        
        if metadata.ecosystems.is_empty() {
            output.push_str("No ecosystems detected.\n");
            return output;
        }
        
        output.push_str(&format!("Found {} ecosystem(s):\n\n", metadata.ecosystems.len()));
        
        for ecosystem in &metadata.ecosystems {
            let status_icon = match ecosystem.status {
                IntrospectionStatus::Complete => "✓",
                IntrospectionStatus::Partial => "⚠",
                IntrospectionStatus::Pending => "○",
                IntrospectionStatus::Failed => "✗",
            };
            
            output.push_str(&format!("{} {} ({})\n", 
                status_icon, 
                ecosystem.name, 
                Self::status_label(&ecosystem.status)
            ));
            
            if !ecosystem.manifests.is_empty() {
                output.push_str("  Manifests:\n");
                for manifest in &ecosystem.manifests {
                    output.push_str(&format!("    • {}\n", manifest.display()));
                }
            }
            
            if !ecosystem.properties.is_empty() {
                output.push_str("  Properties:\n");
                Self::format_properties(&mut output, &ecosystem.properties, 4);
            }
            
            if let Some(env_vars) = ecosystem.properties.get("_env_variables") {
                if let Some(env_obj) = env_vars.as_object() {
                    output.push_str("  Environment Variables:\n");
                    if let Some(plugin_env) = env_obj.get("plugin") {
                        if let Some(plugin_obj) = plugin_env.as_object() {
                            if !plugin_obj.is_empty() {
                                output.push_str("    • From plugins:\n");
                                for (intent_name, intent_env) in plugin_obj {
                                    if let Some(intent_obj) = intent_env.as_object() {
                                        for (key, value) in intent_obj {
                                            if let Some(val_str) = value.as_str() {
                                                output.push_str(&format!("      {}: {}={}\n", intent_name, key, val_str));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(dotenv) = env_obj.get("dotenv") {
                        if let Some(dotenv_obj) = dotenv.as_object() {
                            if !dotenv_obj.is_empty() {
                                output.push_str("    • From .env files:\n");
                                for (file_name, file_env) in dotenv_obj {
                                    if let Some(file_obj) = file_env.as_object() {
                                        for (key, value) in file_obj {
                                            if let Some(val_str) = value.as_str() {
                                                output.push_str(&format!("      {}: {}={}\n", file_name, key, val_str));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            
            output.push('\n');
        }
        
        output
    }

    fn format_properties(output: &mut String, properties: &std::collections::HashMap<String, Value>, indent: usize) {
        let indent_str = " ".repeat(indent);
        
        for (key, value) in properties {
            match value {
                Value::String(s) => {
                    output.push_str(&format!("{}{}: {}\n", indent_str, key, s));
                }
                Value::Number(n) => {
                    output.push_str(&format!("{}{}: {}\n", indent_str, key, n));
                }
                Value::Bool(b) => {
                    output.push_str(&format!("{}{}: {}\n", indent_str, key, b));
                }
                Value::Array(arr) => {
                    output.push_str(&format!("{}{}:\n", indent_str, key));
                    for item in arr {
                        if let Value::String(s) = item {
                            output.push_str(&format!("{}  • {}\n", indent_str, s));
                        } else {
                            output.push_str(&format!("{}  • {}\n", indent_str, Self::value_to_string(item)));
                        }
                    }
                }
                Value::Object(obj) => {
                    output.push_str(&format!("{}{}:\n", indent_str, key));
                    for (k, v) in obj {
                        match v {
                            Value::String(s) => {
                                output.push_str(&format!("{}  {}: {}\n", indent_str, k, s));
                            }
                            Value::Number(n) => {
                                output.push_str(&format!("{}  {}: {}\n", indent_str, k, n));
                            }
                            Value::Bool(b) => {
                                output.push_str(&format!("{}  {}: {}\n", indent_str, k, b));
                            }
                            Value::Array(arr) => {
                                output.push_str(&format!("{}  {}:\n", indent_str, k));
                                for item in arr {
                                    if let Value::String(s) = item {
                                        output.push_str(&format!("{}    • {}\n", indent_str, s));
                                    } else {
                                        output.push_str(&format!("{}    • {}\n", indent_str, Self::value_to_string(item)));
                                    }
                                }
                            }
                            Value::Null => {
                                output.push_str(&format!("{}  {}: (null)\n", indent_str, k));
                            }
                            _ => {
                                output.push_str(&format!("{}  {}: {}\n", indent_str, k, Self::value_to_string(v)));
                            }
                        }
                    }
                }
                Value::Null => {
                    output.push_str(&format!("{}{}: (null)\n", indent_str, key));
                }
            }
        }
    }

    fn value_to_string(value: &Value) -> String {
        match value {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Null => "null".to_string(),
            Value::Array(_) => "[...]".to_string(),
            Value::Object(_) => "{...}".to_string(),
        }
    }

    fn status_label(status: &IntrospectionStatus) -> &'static str {
        match status {
            IntrospectionStatus::Complete => "complete",
            IntrospectionStatus::Partial => "partial",
            IntrospectionStatus::Pending => "pending",
            IntrospectionStatus::Failed => "failed",
        }
    }

    /// Format a string directly
    pub fn format_string(&self, s: &str) -> String {
        match self {
            OutputFormatter::Json => {
                // Escape for JSON string
                serde_json::json!(s).to_string()
            }
            OutputFormatter::Pretty => s.to_string(),
        }
    }
}

impl fmt::Display for OutputFormatter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OutputFormatter::Pretty => write!(f, "pretty"),
            OutputFormatter::Json => write!(f, "json"),
        }
    }
}

impl std::str::FromStr for OutputFormatter {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pretty" | "text" => Ok(OutputFormatter::Pretty),
            "json" => Ok(OutputFormatter::Json),
            _ => Err(format!(
                "Invalid output format '{}'. Use 'pretty', 'text', or 'json'",
                s
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_formatter_parse() {
        assert_eq!(
            "pretty".parse::<OutputFormatter>().unwrap(),
            OutputFormatter::Pretty
        );
        assert_eq!(
            "text".parse::<OutputFormatter>().unwrap(),
            OutputFormatter::Pretty
        );
        assert_eq!(
            "json".parse::<OutputFormatter>().unwrap(),
            OutputFormatter::Json
        );
    }

    #[test]
    fn test_formatter_display() {
        assert_eq!(OutputFormatter::Pretty.to_string(), "pretty");
        assert_eq!(OutputFormatter::Json.to_string(), "json");
    }

    #[test]
    fn test_format_json() {
        let formatter = OutputFormatter::Json;
        let data = serde_json::json!({"test": "value"});
        let result = formatter.format(&data).unwrap();
        assert_eq!(result, r#"{"test":"value"}"#);
    }

    #[test]
    fn test_format_pretty() {
        let formatter = OutputFormatter::Pretty;
        let data = serde_json::json!({"test": "value"});
        let result = formatter.format(&data).unwrap();
        assert!(result.contains("test"));
        assert!(result.contains("value"));
    }

    #[test]
    fn test_format_string_json() {
        let formatter = OutputFormatter::Json;
        let result = formatter.format_string("hello");
        assert_eq!(result, r#""hello""#);
    }

    #[test]
    fn test_format_string_pretty() {
        let formatter = OutputFormatter::Pretty;
        let result = formatter.format_string("hello");
        assert_eq!(result, "hello");
    }
}
