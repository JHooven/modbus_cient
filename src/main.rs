use tokio_modbus::prelude::*;
use tokio_modbus::client::tcp;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Modbus TCP default port is 502
    let addr = "192.168.1.10:502".parse()?;
    let mut ctx = tcp::connect(addr).await?;

    // Read 4 holding registers starting at address 0
    let regs = ctx.read_holding_registers(0, 4).await?;
    println!("holding[0..4] = {:?}", regs);

    // Write a single holding register (address 1 = second register)
    ctx.write_single_register(1, 1234).await?;

    // Read back
    let regs2 = ctx.read_holding_registers(0, 4).await?;
    println!("after write holding[0..4] = {:?}", regs2);

    Ok(())
}
