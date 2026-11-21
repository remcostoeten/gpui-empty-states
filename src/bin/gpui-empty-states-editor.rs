fn main() {
    #[cfg(not(target_family = "wasm"))]
    gpui_empty_states::editor::run(!std::env::args().any(|arg| arg == "--light"));
}
