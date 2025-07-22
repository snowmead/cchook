use crate::cli::Args;
use crate::models::TaskAnalysis;
use std::io::{self, Write};

pub fn log_blocking_message(analysis: &TaskAnalysis, args: &Args, tool_name: &str) {
    // This message is for exit code 2, which Claude will see
    eprintln!("TOOL USE BLOCKED BY TASK MONITOR");
    eprintln!(
        "Score: {}/10 (threshold: {})",
        analysis.adherence_score, args.pre_tool_threshold
    );
    eprintln!("Main Task: {}", analysis.main_task);
    eprintln!("Blocked Action: {}", tool_name);
    eprintln!("Reason: {}", analysis.latest_action_assessment);

    if !analysis.concerns.is_empty() {
        eprintln!("Critical Concerns:");
        for concern in &analysis.concerns {
            eprintln!("  - {}", concern);
        }
    }

    eprintln!("Recommendation: {}", analysis.recommendation);
    io::stderr().flush().ok();
}

pub fn log_startup(args: &Args) {
    if args.debug {
        eprintln!("[DEBUG] Argus Task Monitor Starting");
        eprintln!(
            "[DEBUG] Monitoring: {}",
            if args.monitoring_enabled {
                "Enabled"
            } else {
                "Disabled"
            }
        );
        eprintln!(
            "[DEBUG] Thresholds: adherence={}, blocking={}, min_calls={}",
            args.adherence_threshold, args.pre_tool_threshold, args.min_tool_calls_threshold
        );
        io::stderr().flush().ok();
    }
}

pub fn log_tool_count(current: u32, threshold: u32, debug: bool) {
    if debug {
        eprintln!("[DEBUG] Tool Call Count: {}/{}", current, threshold);
        if current < threshold {
            eprintln!(
                "[DEBUG] Waiting for {} more calls before analysis",
                threshold - current
            );
        } else {
            eprintln!("[DEBUG] Threshold reached, performing analysis");
        }
        io::stderr().flush().ok();
    }
}

pub fn log_hook_input(tool_name: &str, debug: bool) {
    if debug {
        eprintln!("[DEBUG] Hook Input Received: Tool={}", tool_name);
        io::stderr().flush().ok();
    }
}

pub fn log_analysis_start(debug: bool) {
    if debug {
        eprintln!("[DEBUG] Starting Task Adherence Analysis");
        io::stderr().flush().ok();
    }
}

pub fn log_exit(code: i32, reason: &str, debug: bool) {
    if debug {
        eprintln!("[DEBUG] Exiting with code {}: {}", code, reason);
        io::stderr().flush().ok();
    }
}
