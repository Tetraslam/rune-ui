use crate::formula::*;
use Format::*;
pub const TABS: [(&str, &str); 3] = [
    ("fleet", "GPU Fleet"),
    ("training", "Training Run"),
    ("econ", "Unit Econ"),
];
pub const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];
#[derive(Clone, PartialEq)]
pub struct Sheet {
    pub raw: Vec<String>,
    pub formats: Vec<Format>,
    pub values: Vec<Value>,
}
impl Sheet {
    pub fn refresh(&mut self) {
        self.values = evaluate(&self.raw)
    }
    pub fn display(&self, i: usize) -> String {
        self.values[i].display(self.formats[i])
    }
    pub fn new(id: usize) -> Self {
        let mut raw = vec![String::new(); SIZE];
        let mut formats = vec![Integer; SIZE];
        let (heads, inputs, units, usage, primary, extra) = match id {
            0 => (
                [
                    "Month",
                    "H200 nodes",
                    "Utilization",
                    "Compute",
                    "Network",
                    "Spend",
                ],
                [
                    "Node / hour",
                    "24.50",
                    "Egress rate",
                    "0.12",
                    "Budget / mo",
                    "450000",
                ],
                [18, 22, 24, 28, 30, 32, 38, 40],
                [72, 81, 75, 86, 68, 83, 88, 91],
                "B@*C@*730*B12",
                "D@*D12+B@*240",
            ),
            1 => (
                [
                    "Month",
                    "Run hours",
                    "Efficiency",
                    "Training",
                    "Checkpoints",
                    "Spend",
                ],
                [
                    "Target GPUs",
                    "256",
                    "GPU / hour",
                    "3.25",
                    "Budget / mo",
                    "340000",
                ],
                [240, 264, 320, 288, 360, 370, 390, 416],
                [82, 84, 88, 81, 90, 82, 92, 94],
                "B@*B12*D12/C@",
                "B@*45",
            ),
            _ => (
                [
                    "Month",
                    "Seats",
                    "Paid share",
                    "Recurring",
                    "Expansion",
                    "Revenue",
                ],
                [
                    "Seat price",
                    "49",
                    "Upsell rate",
                    "0.18",
                    "Target / mo",
                    "50000",
                ],
                [840, 975, 1140, 1200, 1460, 1580, 1820, 1920],
                [64, 68, 71, 75, 78, 74, 80, 85],
                "B@*C@*B12",
                "D@*D12",
            ),
        };
        for c in 0..COLS {
            raw[c] = heads[c].into();
            raw[66 + c] = inputs[c].into()
        }
        formats[67] = if id == 1 { Integer } else { Currency };
        formats[69] = if id == 1 { Currency } else { Percent };
        formats[71] = Currency;
        for i in 0..8 {
            let r = (i + 2).to_string();
            let base = (i + 1) * COLS;
            raw[base..base + 6].clone_from_slice(&[
                MONTHS[i].into(),
                units[i].to_string(),
                format!("0.{}", usage[i]),
                format!("={}", primary.replace('@', &r)),
                format!("={}", extra.replace('@', &r)),
                format!("=SUM(D{r}:E{r})"),
            ]);
        }
        for r in 1..=9 {
            formats[r * 6 + 2] = Percent;
            formats[r * 6 + 3..r * 6 + 6].fill(Currency)
        }
        raw[54..60].clone_from_slice(
            &[
                "Period",
                "=AVG(B2:B9)",
                "=AVG(C2:C9)",
                "=SUM(D2:D9)",
                "=SUM(E2:E9)",
                "=SUM(F2:F9)",
            ]
            .map(String::from),
        );
        raw[60] = "Assumptions".into();
        let values = evaluate(&raw);
        Self {
            raw,
            formats,
            values,
        }
    }
}
