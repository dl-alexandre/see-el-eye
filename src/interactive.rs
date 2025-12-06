use crate::env_scanner::EnvScanner;
use crate::introspect::PluginIntrospector;
use crate::plugin::Plugin;
use crate::schema::{EcosystemMetadata, IntrospectionStatus};
use std::io::{self, Write};
use std::path::PathBuf;
use std::fs;
use serde_json::Value;

pub struct InteractiveMode;

impl InteractiveMode {
    pub fn run(
        ecosystems: &[EcosystemMetadata],
        plugins: &[Plugin],
        introspector: &PluginIntrospector,
        project_path: &PathBuf,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if ecosystems.is_empty() {
            println!("No ecosystems detected.");
            return Ok(());
        }

        println!("Detected {} ecosystem(s):", ecosystems.len());
        for (idx, ecosystem) in ecosystems.iter().enumerate() {
            let status_icon = match ecosystem.status {
                IntrospectionStatus::Complete => "✓",
                IntrospectionStatus::Partial => "⚠",
                IntrospectionStatus::Pending => "○",
                IntrospectionStatus::Failed => "✗",
            };
            println!("  {}. {} {} ({})", idx + 1, status_icon, ecosystem.name, Self::status_label(&ecosystem.status));
        }

        let selected_ecosystem = if ecosystems.len() == 1 {
            &ecosystems[0]
        } else {
            let choice = Self::prompt_choice(
                &format!("\nSelect ecosystem (1-{}): ", ecosystems.len()),
                1..=ecosystems.len(),
            )?;
            &ecosystems[choice - 1]
        };

        let matching_plugin = plugins
            .iter()
            .find(|p| p.language.to_lowercase() == selected_ecosystem.name.to_lowercase());

        let plugin = match matching_plugin {
            Some(p) => p,
            None => {
                println!("No plugin found for ecosystem: {}", selected_ecosystem.name);
                return Ok(());
            }
        };

        let available_intents: Vec<_> = plugin
            .intents
            .iter()
            .filter(|(name, _)| *name != "introspect")
            .collect();

        if available_intents.is_empty() {
            println!("\nNo actions available for {}.", selected_ecosystem.name);
            return Ok(());
        }

        loop {
            println!("\nAvailable actions for {}:", selected_ecosystem.name);
            println!("  0. exit - Quit interactive mode");
            println!("  e. env - Show environment variables");
            for (idx, (name, intent)) in available_intents.iter().enumerate() {
                let desc = intent
                    .description
                    .as_ref()
                    .map(|d| format!(" - {}", d))
                    .unwrap_or_default();
                let cmd = intent.command.join(" ");
                println!("  {}. {}{}", idx + 1, name, desc);
                println!("     Command: {}", cmd);
            }

            let mut input_choice = String::new();
            let (choice_num, use_modifier, show_env) = loop {
                print!("\nSelect action (0-e-{}) [0 to exit, add ! to run all/modified]: ", available_intents.len());
                io::stdout().flush()?;
                input_choice.clear();
                io::stdin().read_line(&mut input_choice)?;
                let trimmed = input_choice.trim();
                
                if trimmed == "exit" || trimmed == "q" || trimmed == "0" {
                    return Ok(());
                }
                
                if trimmed == "e" || trimmed == "env" {
                    break (0, false, true);
                }
                
                let use_modifier = trimmed.ends_with('!');
                let num_str = if use_modifier {
                    &trimmed[..trimmed.len().saturating_sub(1)]
                } else {
                    trimmed
                };
                
                match num_str.parse::<usize>() {
                    Ok(n) if (1..=available_intents.len()).contains(&n) => break (n, use_modifier, false),
                    _ => println!("Please enter a number between 0 and {}, 'e' for env vars, or optionally followed by ! (e.g., 2!)", available_intents.len()),
                }
            };

            if show_env {
                Self::display_env_variables(selected_ecosystem, plugin, project_path)?;
                print!("\n[Press Enter to return to menu]");
                io::stdout().flush()?;
                let mut _buffer = String::new();
                io::stdin().read_line(&mut _buffer)?;
                continue;
            }

            let (intent_name, intent) = &available_intents[choice_num - 1];

            if intent_name.as_str() == "test" && plugin.id == "node" {
                if let Some(test_scripts) = Self::get_node_test_scripts(selected_ecosystem, project_path)? {
                    if test_scripts.len() > 1 {
                        if use_modifier {
                            Self::run_all_tests(&test_scripts, introspector, plugin)?;
                            continue;
                        }
                        Self::select_test_script(&test_scripts, introspector, plugin)?;
                        continue;
                    }
                }
            }

            if intent_name.as_str() == "build" && use_modifier && plugin.id == "rust" {
                let release_intent = crate::plugin::Intent {
                    command: vec!["cargo".to_string(), "build".to_string(), "--release".to_string()],
                    description: Some("Build Rust project (release)".to_string()),
                    parse: crate::plugin::ParseStrategy::None,
                    timeout_seconds: Some(300),
                    env: None,
                };
                let cmd_str = release_intent.command.join(" ");
                println!("\nCommand: {}", cmd_str);
                println!("Executing...\n");
                
                match introspector.execute_intent(&plugin.id, &release_intent) {
                    Ok(result) => {
                        if let Some(exit_code) = result.get("exit_code").and_then(|v| v.as_i64()) {
                            if exit_code == 0 {
                                println!("\n✓ Build (release) completed successfully");
                            } else {
                                println!("\n✗ Build (release) completed with exit code: {}", exit_code);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Error executing build: {}", e);
                        return Err(e.into());
                    }
                }
                continue;
            }

            let cmd_str = intent.command.join(" ");

            println!("\nCommand: {}", cmd_str);
            println!("Executing...\n");
            
            match introspector.execute_intent(&plugin.id, intent) {
                Ok(result) => {
                    use crate::plugin::ParseStrategy;
                    if intent.parse == ParseStrategy::None {
                        if let Some(exit_code) = result.get("exit_code").and_then(|v| v.as_i64()) {
                            if exit_code == 0 {
                                println!("\n✓ Action completed successfully");
                            } else {
                                println!("\n✗ Action completed with exit code: {}", exit_code);
                            }
                        }
                    } else {
                        println!("\nResult: {}", serde_json::to_string_pretty(&result)?);
                    }
                }
                Err(e) => {
                    eprintln!("Error executing action: {}", e);
                    return Err(e.into());
                }
            }
        }
    }

    fn prompt_choice(prompt: &str, range: std::ops::RangeInclusive<usize>) -> Result<usize, Box<dyn std::error::Error>> {
        loop {
            print!("{}", prompt);
            io::stdout().flush()?;

            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let input = input.trim();

            match input.parse::<usize>() {
                Ok(n) if range.contains(&n) => return Ok(n),
                _ => println!("Please enter a number between {} and {}", range.start(), range.end()),
            }
        }
    }

    fn prompt_choice_with_exit(prompt: &str, range: std::ops::RangeInclusive<usize>) -> Result<usize, Box<dyn std::error::Error>> {
        loop {
            print!("{}", prompt);
            io::stdout().flush()?;

            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let input = input.trim().to_lowercase();

            if input == "exit" || input == "q" || input == "0" {
                return Ok(0);
            }

            match input.parse::<usize>() {
                Ok(n) if range.contains(&n) => return Ok(n),
                _ => println!("Please enter a number between 0 and {}, or 'exit'/'q' to quit", range.end()),
            }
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

    fn get_node_test_scripts(ecosystem: &EcosystemMetadata, _project_path: &PathBuf) -> Result<Option<Vec<String>>, Box<dyn std::error::Error>> {
        let package_json_path = ecosystem.manifests.iter()
            .find(|p| p.file_name().and_then(|n| n.to_str()) == Some("package.json"));

        let package_json_path = match package_json_path {
            Some(p) => p,
            None => return Ok(None),
        };

        let content = fs::read_to_string(&package_json_path)?;
        let json: Value = serde_json::from_str(&content)?;
        
        let scripts = json.get("scripts")
            .and_then(|s| s.as_object())
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "No scripts found in package.json"))?;

        let test_scripts: Vec<String> = scripts.keys()
            .filter(|k| k.starts_with("test"))
            .cloned()
            .collect();

        if test_scripts.is_empty() {
            Ok(None)
        } else {
            Ok(Some(test_scripts))
        }
    }

    fn select_test_script(
        test_scripts: &[String],
        introspector: &PluginIntrospector,
        plugin: &Plugin,
    ) -> Result<(), Box<dyn std::error::Error>> {
        println!("\nMultiple test scripts found:");
        println!("  0. exit - Go back");
        for (idx, script) in test_scripts.iter().enumerate() {
            println!("  {}. {}", idx + 1, script);
        }
        println!("  !. Run all tests");

        loop {
            print!("\nSelect test script (0-{}, ! for all): ", test_scripts.len());
            io::stdout().flush()?;

            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let input = input.trim();

            if input == "exit" || input == "q" || input == "0" {
                return Ok(());
            }

            if input == "!" {
                return Self::run_all_tests(test_scripts, introspector, plugin);
            }

            match input.parse::<usize>() {
                Ok(n) if (1..=test_scripts.len()).contains(&n) => {
                    let script_name = &test_scripts[n - 1];
                    return Self::run_test_script(script_name, introspector, plugin);
                }
                _ => println!("Please enter a number between 0 and {}, or '!' to run all", test_scripts.len()),
            }
        }
    }

    fn run_test_script(
        script_name: &str,
        introspector: &PluginIntrospector,
        plugin: &Plugin,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let intent = crate::plugin::Intent {
            command: vec!["npm".to_string(), "run".to_string(), script_name.to_string()],
            description: Some(format!("Run {}", script_name)),
            parse: crate::plugin::ParseStrategy::None,
            timeout_seconds: Some(300),
            env: None,
        };

        println!("\nCommand: npm run {}", script_name);
        println!("Executing...\n");

        match introspector.execute_intent(&plugin.id, &intent) {
            Ok(result) => {
                if let Some(exit_code) = result.get("exit_code").and_then(|v| v.as_i64()) {
                    if exit_code == 0 {
                        println!("\n✓ Test script '{}' completed successfully", script_name);
                    } else {
                        println!("\n✗ Test script '{}' completed with exit code: {}", script_name, exit_code);
                    }
                }
            }
            Err(e) => {
                eprintln!("Error executing test script: {}", e);
                return Err(e.into());
            }
        }

        Ok(())
    }

    fn run_all_tests(
        test_scripts: &[String],
        introspector: &PluginIntrospector,
        plugin: &Plugin,
    ) -> Result<(), Box<dyn std::error::Error>> {
        println!("\nRunning all test scripts...\n");

        for script_name in test_scripts {
            println!("Running: npm run {}", script_name);
            let intent = crate::plugin::Intent {
                command: vec!["npm".to_string(), "run".to_string(), script_name.to_string()],
                description: Some(format!("Run {}", script_name)),
                parse: crate::plugin::ParseStrategy::None,
                timeout_seconds: Some(300),
                env: None,
            };

            match introspector.execute_intent(&plugin.id, &intent) {
                Ok(result) => {
                    if let Some(exit_code) = result.get("exit_code").and_then(|v| v.as_i64()) {
                        if exit_code == 0 {
                            println!("✓ {} completed successfully\n", script_name);
                        } else {
                            println!("✗ {} completed with exit code: {}\n", script_name, exit_code);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error executing {}: {}\n", script_name, e);
                }
            }
        }

        println!("All test scripts completed.");
        Ok(())
    }

    fn display_env_variables(
        ecosystem: &EcosystemMetadata,
        plugin: &Plugin,
        project_path: &PathBuf,
    ) -> Result<(), Box<dyn std::error::Error>> {
        println!("\nEnvironment Variables for {}:", ecosystem.name);
        
        let mut has_any = false;
        
        let plugin_env_vars: Vec<_> = plugin
            .intents
            .iter()
            .filter_map(|(intent_name, intent)| {
                intent.env.as_ref().map(|env| (intent_name.clone(), env.clone()))
            })
            .collect();
        
        if !plugin_env_vars.is_empty() {
            has_any = true;
            println!("  From plugin intents:");
            for (intent_name, env_vars) in plugin_env_vars {
                for (key, value) in env_vars {
                    println!("    {}: {}={}", intent_name, key, value);
                }
            }
        }
        
        let dotenv_files = EnvScanner::scan_project(project_path);
        if !dotenv_files.is_empty() {
            has_any = true;
            println!("  From .env files:");
            for env_file in dotenv_files {
                let file_name = env_file.file_path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown");
                for (key, value) in env_file.variables {
                    println!("    {}: {}={}", file_name, key, value);
                }
            }
        }
        
        let current_env_vars: Vec<_> = std::env::vars()
            .filter(|(key, _)| {
                key.starts_with(ecosystem.name.to_uppercase().as_str()) ||
                key.contains("_") && key.len() > 3
            })
            .take(10)
            .collect();
        
        if !current_env_vars.is_empty() {
            has_any = true;
            println!("  Currently set:");
            for (key, value) in current_env_vars {
                let display_value = if value.len() > 50 {
                    format!("{}...", &value[..50])
                } else {
                    value
                };
                println!("    {}={}", key, display_value);
            }
        }
        
        if !has_any {
            println!("  No environment variables detected.");
        }
        
        Ok(())
    }
}

