use std::io;

use termroom::run;
#[tokio::main(flavor = "current_thread")]
async fn main() -> io::Result<()> {
    run().await?;
    Ok(())
}
