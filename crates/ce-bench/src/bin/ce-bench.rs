// SPDX-License-Identifier: Apache-2.0
//! Prints the default sweep as JSON lines. DEMO-ONLY; local-host numbers only.
fn main() {
    for s in sik_ce_bench::default_sweep() {
        println!(
            "{}",
            serde_json::json!({"op": s.op, "n": s.n, "cpu": s.cpu, "mem": s.mem, "source": "local-host-cost-model"})
        );
    }
}
