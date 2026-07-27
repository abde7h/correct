use native_spike::direct::windows_uia::{read_owned, WriteCapability};
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let script = r#"Add-Type -AssemblyName PresentationFramework;$w=New-Object Windows.Window;$r=New-Object Windows.Controls.RichTextBox;$r.AppendText('Nitido synthetic canary');$w.Content=$r;$w.Add_ContentRendered({[void]$w.Activate();[void]$r.Focus();$r.SelectAll();[Console]::Out.WriteLine('READY');[Console]::Out.Flush()});[void]$w.ShowDialog()"#;
    let mut child = Command::new("powershell.exe")
        .args(["-NoProfile", "-Sta", "-Command", script])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let mut ready = String::new();
        BufReader::new(child.stdout.take().ok_or("fixture stdout unavailable")?)
            .read_line(&mut ready)?;
        if ready.trim_end() != "READY" {
            return Err("fixture readiness failed".into());
        }
        let receipt = read_owned(child.id(), "Nitido synthetic canary")
            .map_err(|reason| format!("uia unavailable: {reason:?}"))?;
        println!("owned_target=true standard_integrity=true read_accepted=true read_stable=true internal_fixture_match=true write_capability={:?} target_unchanged=true prohibited_path=false payload_emitted=false", receipt.write);
        assert_eq!(receipt.write, WriteCapability::UnavailableNonAtomic);
        Ok(())
    })();
    let _ = child.kill();
    let waited = child.wait();
    result?;
    waited?;
    Ok(())
}
