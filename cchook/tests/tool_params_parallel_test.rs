//! Parallel test for tool parameter deserialization
//!
//! This test queries Claude Code in parallel for tool schemas and validates
//! that our structs can properly deserialize the parameter formats.

use cchook::params::*;
use serde_json::Value;
use std::process::Command;
use std::time::Instant;

/// Extract the JSON schema from Claude's response
fn extract_json_from_response(response: &str) -> Result<Value, String> {
    // Claude returns a wrapper with the actual JSON in the "result" field
    let wrapper: Value = serde_json::from_str(response)
        .map_err(|e| format!("Failed to parse response wrapper: {}", e))?;

    // Extract the result field which contains the JSON in markdown
    let result = wrapper
        .get("result")
        .and_then(|r| r.as_str())
        .ok_or("No result field in response")?;

    // Extract JSON from markdown code block
    let json_start = result.find("```json\n").ok_or("No JSON block found")?;
    let json_end = result[json_start + 8..]
        .find("```")
        .ok_or("No closing JSON block")?;
    let json_str = &result[json_start + 8..json_start + 8 + json_end];

    // Clean up the JSON string (remove trailing whitespace)
    let json_str = json_str.trim();

    serde_json::from_str(json_str).map_err(|e| format!("Failed to parse JSON from result: {}", e))
}

/// Query Claude for a tool's schema using sonnet model
fn query_tool_schema(tool_name: &str) -> Result<Value, String> {
    let prompt = format!(
        "Show me a valid JSON example of {} tool parameters with all fields populated. \
         Include both required and optional fields with realistic values.",
        tool_name
    );

    let output = Command::new("claude")
        .args(&["--model", "sonnet", "--output-format", "json", &prompt])
        .output()
        .map_err(|e| format!("Failed to execute claude: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "Claude command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let response = String::from_utf8(output.stdout).map_err(|e| format!("Invalid UTF-8: {}", e))?;

    extract_json_from_response(&response)
}

/// Test that a parameter struct can deserialize a JSON value
fn test_deserialization<T: serde::de::DeserializeOwned>(
    tool_name: &str,
    json: &Value,
) -> Result<(), String> {
    // Check if this is a HookInput structure and extract tool_input
    let params_json = if json.get("hook_event_name").is_some() && json.get("tool_input").is_some() {
        json.get("tool_input").unwrap()
    } else {
        json
    };

    match serde_json::from_value::<T>(params_json.clone()) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("{}: {}", tool_name, e)),
    }
}

#[tokio::test]
async fn test_tool_params_parallel() {
    println!("\n🚀 Testing parameter deserialization in parallel with Claude (sonnet)...\n");

    let start = Instant::now();

    // Check if claude is available
    if Command::new("claude").arg("--version").output().is_err() {
        println!("⚠️  Claude not available, skipping live tests");
        return;
    }

    // Define test cases
    let test_cases = vec![
        ("Bash", "BashParams"),
        ("Edit", "EditParams"),
        ("Read", "ReadParams"),
        ("Write", "WriteParams"),
        ("Glob", "GlobParams"),
        ("Grep", "GrepParams"),
        ("LS", "LSParams"),
        ("Task", "TaskParams"),
        ("WebFetch", "WebFetchParams"),
        ("WebSearch", "WebSearchParams"),
        ("MultiEdit", "MultiEditParams"),
        ("TodoWrite", "TodoWriteParams"),
        ("NotebookRead", "NotebookReadParams"),
        ("NotebookEdit", "NotebookEditParams"),
    ];

    // Create async tasks for parallel execution
    let mut handles = Vec::new();

    for (tool_name, struct_name) in test_cases {
        let handle = tokio::spawn(async move {
            let result = tokio::task::spawn_blocking(move || query_tool_schema(tool_name))
                .await
                .unwrap();

            match result {
                Ok(json) => {
                    // Test deserialization based on struct type
                    let test_result = match struct_name {
                        "BashParams" => test_deserialization::<BashParams>(tool_name, &json),
                        "EditParams" => test_deserialization::<EditParams>(tool_name, &json),
                        "ReadParams" => test_deserialization::<ReadParams>(tool_name, &json),
                        "WriteParams" => test_deserialization::<WriteParams>(tool_name, &json),
                        "GlobParams" => test_deserialization::<GlobParams>(tool_name, &json),
                        "GrepParams" => test_deserialization::<GrepParams>(tool_name, &json),
                        "LSParams" => test_deserialization::<LSParams>(tool_name, &json),
                        "TaskParams" => test_deserialization::<TaskParams>(tool_name, &json),
                        "WebFetchParams" => {
                            test_deserialization::<WebFetchParams>(tool_name, &json)
                        }
                        "WebSearchParams" => {
                            test_deserialization::<WebSearchParams>(tool_name, &json)
                        }
                        "MultiEditParams" => {
                            test_deserialization::<MultiEditParams>(tool_name, &json)
                        }
                        "TodoWriteParams" => {
                            test_deserialization::<TodoWriteParams>(tool_name, &json)
                        }
                        "NotebookReadParams" => {
                            test_deserialization::<NotebookReadParams>(tool_name, &json)
                        }
                        "NotebookEditParams" => {
                            test_deserialization::<NotebookEditParams>(tool_name, &json)
                        }
                        _ => Err(format!("Unknown struct type: {}", struct_name)),
                    };

                    (tool_name, json, test_result)
                }
                Err(e) => (tool_name, Value::Null, Err(e)),
            }
        });

        handles.push(handle);
    }

    // Wait for all tasks to complete and collect results
    let mut errors = Vec::new();
    let mut successes = 0;

    for handle in handles {
        let (tool_name, json, result) = handle.await.unwrap();

        match result {
            Ok(()) => {
                println!("✅ {} - Deserialization successful", tool_name);
                if json != Value::Null {
                    // Show the actual parameters, not the full HookInput
                    let params_to_show = if json.get("hook_event_name").is_some()
                        && json.get("tool_input").is_some()
                    {
                        json.get("tool_input").unwrap()
                    } else {
                        &json
                    };
                    println!(
                        "   Example: {}",
                        serde_json::to_string(params_to_show).unwrap_or_default()
                    );
                }
                successes += 1;
            }
            Err(e) => {
                println!("❌ {} - {}", tool_name, e);
                if json != Value::Null {
                    println!(
                        "   Received JSON: {}",
                        serde_json::to_string(&json).unwrap_or_default()
                    );
                }
                errors.push(format!("{}: {}", tool_name, e));
            }
        }
    }

    let elapsed = start.elapsed();

    // Summary
    println!("\n📊 Summary:");
    println!("   ⏱️  Completed in {:.2}s", elapsed.as_secs_f64());
    println!("   ✅ {} tools passed", successes);

    if !errors.is_empty() {
        println!("   ❌ {} tools failed:", errors.len());
        for error in &errors {
            println!("      - {}", error);
        }
        panic!("Some tools failed deserialization");
    } else {
        println!("   🎉 All tools deserialized successfully!");
    }
}

#[test]
fn test_bash_params_sync() {
    // Keep a simple sync test for quick validation
    let example = serde_json::json!({
        "command": "ls -la",
        "description": "List all files",
        "timeout": 5000
    });

    match serde_json::from_value::<BashParams>(example) {
        Ok(params) => {
            assert_eq!(params.command, "ls -la");
            assert_eq!(params.description, Some("List all files".to_string()));
            assert_eq!(params.timeout, Some(5000));
        }
        Err(e) => panic!("Failed to deserialize BashParams: {}", e),
    }
}
