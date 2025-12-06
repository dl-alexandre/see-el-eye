use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub struct EnvScanner;

#[derive(Debug, Clone)]
pub struct EnvFileData {
    pub file_path: PathBuf,
    pub variables: HashMap<String, String>,
}

impl EnvScanner {
    pub fn scan_project(project_path: &Path) -> Vec<EnvFileData> {
        let mut results = Vec::new();
        
        let env_patterns = vec![".env", ".env.local", ".env.development", ".env.production", ".env.test"];
        
        for pattern in env_patterns {
            let env_path = project_path.join(pattern);
            if env_path.exists() {
                if let Ok(env_data) = Self::parse_env_file(&env_path) {
                    results.push(env_data);
                }
            }
        }
        
        results
    }
    
    fn parse_env_file(path: &Path) -> Result<EnvFileData, std::io::Error> {
        let content = fs::read_to_string(path)?;
        let mut variables = HashMap::new();
        
        for line in content.lines() {
            let line = line.trim();
            
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            
            if let Some(equal_pos) = line.find('=') {
                let key = line[..equal_pos].trim().to_string();
                let value = line[equal_pos + 1..].trim().to_string();
                
                let value = Self::unquote_value(&value);
                
                if !key.is_empty() {
                    variables.insert(key, value);
                }
            }
        }
        
        Ok(EnvFileData {
            file_path: path.to_path_buf(),
            variables,
        })
    }
    
    fn unquote_value(value: &str) -> String {
        let trimmed = value.trim();
        if (trimmed.starts_with('"') && trimmed.ends_with('"')) ||
           (trimmed.starts_with('\'') && trimmed.ends_with('\'')) {
            trimmed[1..trimmed.len() - 1].to_string()
        } else {
            trimmed.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs::write;
    
    #[test]
    fn test_parse_env_file() {
        let temp_dir = TempDir::new().unwrap();
        let env_path = temp_dir.path().join(".env");
        
        let content = r#"
# Comment line
KEY1=value1
KEY2=value2
KEY3="quoted value"
KEY4='single quoted'
KEY5=value with spaces
"#;
        
        write(&env_path, content).unwrap();
        
        let result = EnvScanner::parse_env_file(&env_path).unwrap();
        assert_eq!(result.variables.get("KEY1"), Some(&"value1".to_string()));
        assert_eq!(result.variables.get("KEY2"), Some(&"value2".to_string()));
        assert_eq!(result.variables.get("KEY3"), Some(&"quoted value".to_string()));
        assert_eq!(result.variables.get("KEY4"), Some(&"single quoted".to_string()));
        assert_eq!(result.variables.get("KEY5"), Some(&"value with spaces".to_string()));
    }
    
    #[test]
    fn test_scan_project() {
        let temp_dir = TempDir::new().unwrap();
        let env_path = temp_dir.path().join(".env");
        write(&env_path, "TEST_KEY=test_value\n").unwrap();
        
        let results = EnvScanner::scan_project(temp_dir.path());
        assert!(!results.is_empty());
        assert_eq!(results[0].variables.get("TEST_KEY"), Some(&"test_value".to_string()));
    }
}

