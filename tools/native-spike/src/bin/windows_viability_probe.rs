use native_spike::windows_viability::observe_windows_viability;

fn main() {
    match observe_windows_viability() {
        Ok(outcome) => println!("{outcome:?}"),
        Err(error) => println!("WindowsViabilityProbeUnavailable({error:?})"),
    }
}
