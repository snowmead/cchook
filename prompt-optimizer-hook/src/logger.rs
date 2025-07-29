use crate::cli::Args;
use crate::models::OptimizationResult;

/// Log startup information
pub fn log_startup(args: &Args) {
    if args.debug {
        eprintln!("🚀 Prompt Optimizer Hook v{}", env!("CARGO_PKG_VERSION"));
        eprintln!("   Model: {}", args.model);
        eprintln!("   Strategies: {:?}", args.strategies);
        eprintln!("   Min length: {}", args.min_prompt_length);
        eprintln!("   Max length: {}", args.max_prompt_length);
        eprintln!("   Enabled: {}", args.enabled);
        eprintln!("   Fail open: {}", args.fail_open);
    }
}

/// Log hook input
pub fn log_input(prompt: &str, debug: bool) {
    if debug {
        eprintln!("📥 Received prompt (length: {})", prompt.len());
        if prompt.len() <= 100 {
            eprintln!("   Content: {}", prompt);
        } else {
            eprintln!("   Content: {}...", &prompt[..100]);
        }
    }
}

/// Log optimization start
pub fn log_optimization_start(debug: bool) {
    if debug {
        eprintln!("🔄 Starting prompt optimization...");
    }
}

/// Log optimization result
pub fn log_optimization_result(result: &OptimizationResult, debug: bool) {
    if debug {
        eprintln!("✨ Optimization complete!");
        eprintln!("   Confidence: {}/10", result.confidence_score);
        eprintln!("   Original was clear: {}", result.original_was_clear);
        eprintln!("   Improvements: {}", result.improvements.len());
        for improvement in &result.improvements {
            eprintln!("     - {}", improvement);
        }
        eprintln!(
            "   Optimized prompt length: {} chars",
            result.optimized_prompt.len()
        );
        eprintln!("   Optimized prompt preview:");
        if result.optimized_prompt.len() <= 200 {
            eprintln!("     {}", result.optimized_prompt.replace('\n', "\n     "));
        } else {
            let preview = &result.optimized_prompt[..200];
            eprintln!("     {}...", preview.replace('\n', "\n     "));
        }
    }
}

/// Log when optimization is skipped
pub fn log_skip_reason(reason: &str, debug: bool) {
    if debug {
        eprintln!("⏭️  Skipping optimization: {}", reason);
    }
}

/// Log errors
pub fn log_error(error: &str, debug: bool) {
    if debug {
        eprintln!("❌ Error: {}", error);
    }
}

/// Log exit
pub fn log_exit(code: i32, message: &str, debug: bool) {
    if debug {
        eprintln!("🏁 Exiting with code {}: {}", code, message);
    }
}
