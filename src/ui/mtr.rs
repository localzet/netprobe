pub async fn run_mtr(args: &Args) {
    use crossterm::{terminal, cursor, style};

    terminal::enable_raw_mode().unwrap();
    print!("{}", terminal::Clear(terminal::ClearType::All));

    loop {
        // Обновляем каждые 2 секунды
        let report = probe::run_trace(args).await.unwrap();
        print!("{}", cursor::MoveTo(0, 0));
        report::print_report(&report);

        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
    }
}