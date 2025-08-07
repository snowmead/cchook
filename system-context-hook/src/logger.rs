//! Logging utilities for system context hook

use std::io::Write;

/// Log startup information
pub fn log_startup(args: &crate::cli::Args) {
    if args.debug {
        eprintln!("[system-context-hook] Starting up");
        eprintln!("[system-context-hook] Model: {}", args.model);
        eprintln!(
            "[system-context-hook] Warning threshold: {}%",
            args.warning_threshold
        );
        eprintln!(
            "[system-context-hook] Critical threshold: {}%",
            args.critical_threshold
        );
        eprintln!("[system-context-hook] Format: {:?}", args.format);
        eprintln!(
            "[system-context-hook] Cache duration: {}s",
            args.cache_duration
        );
        eprintln!("[system-context-hook] Disabled: {}", args.disabled);
        if let Some(window) = args.context_window_size {
            eprintln!(
                "[system-context-hook] Context window override: {} tokens",
                window
            );
        }
        std::io::stderr().flush().ok();
    }
}

/// Log event processing
pub fn log_event(event_type: &str, tool_name: Option<&str>, debug: bool) {
    if debug {
        if let Some(tool) = tool_name {
            eprintln!(
                "[system-context-hook] Processing {} event for tool: {}",
                event_type, tool
            );
        } else {
            eprintln!("[system-context-hook] Processing {} event", event_type);
        }
        std::io::stderr().flush().ok();
    }
}

/// Log cache hit
pub fn log_cache_hit(session_id: &str, debug: bool) {
    if debug {
        eprintln!(
            "[system-context-hook] Cache hit for session: {}",
            session_id
        );
    }
}

/// Log cache miss
pub fn log_cache_miss(session_id: &str, debug: bool) {
    if debug {
        eprintln!(
            "[system-context-hook] Cache miss for session: {}",
            session_id
        );
    }
}

/// Log API request
pub fn log_api_request(token_count: usize, debug: bool) {
    if debug {
        eprintln!(
            "[system-context-hook] API returned token count: {}",
            token_count
        );
    }
}

/// Log error
pub fn log_error(error: &str, debug: bool) {
    if debug {
        eprintln!("[system-context-hook] ERROR: {}", error);
    }
}

/// Log skip reason
pub fn log_skip_reason(reason: &str, debug: bool) {
    if debug {
        eprintln!("[system-context-hook] Skipping: {}", reason);
    }
}

/// Log output
pub fn log_output(message: &str, debug: bool) {
    if debug {
        eprintln!("[system-context-hook] Output: {}", message);
    }
}

/// Log when hook is processing
pub fn log_processing_start(session_id: &str, debug: bool) {
    if debug {
        eprintln!(
            "[system-context-hook] Starting to process event for session: {}",
            session_id
        );
        std::io::stderr().flush().ok();
    }
}

/// Log transcript parsing
pub fn log_transcript_parsing(path: &str, message_count: usize, debug: bool) {
    if debug {
        eprintln!(
            "[system-context-hook] Parsed {} messages from transcript: {}",
            message_count, path
        );
        std::io::stderr().flush().ok();
    }
}

/// Log when output is being sent
pub fn log_sending_output(format: &str, token_count: usize, debug: bool) {
    if debug {
        eprintln!(
            "[system-context-hook] Sending {} format output to stdout for {} tokens",
            format, token_count
        );
        std::io::stderr().flush().ok();
    }
}

/// Log hook completion
pub fn log_completion(result: &str, debug: bool) {
    if debug {
        eprintln!(
            "[system-context-hook] Hook completed with result: {}",
            result
        );
        std::io::stderr().flush().ok();
    }
}

/// Log diagnostic information
pub fn log_diagnostic(message: &str, debug: bool) {
    if debug {
        eprintln!("[system-context-hook] DIAGNOSTIC: {}", message);
        std::io::stderr().flush().ok();
    }
}
