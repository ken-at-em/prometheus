use anyhow::Result;

fn main() -> Result<()> {
    prometheus::tui::run()
}
