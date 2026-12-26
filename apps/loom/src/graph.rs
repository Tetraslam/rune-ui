//! Single-block training estimate, not a whole-model benchmark. Decimal SI units.
//! Count a MAC as two FLOPs, dense attention (including masked lanes), and two
//! reverse matmuls per forward matmul. Excludes communication, allocator slack,
//! launch overhead and transient workspace. Saved outputs are charged to producers.
pub const N: usize = 9;
pub const PRESETS: [(&str, &str); 3] = [
    ("llama", "LLaMA-8B Block"),
    ("moe", "MoE-32B Router"),
    ("vit", "ViT-H Encoder"),
];
pub const DTYPES: [&str; 3] = ["FP32", "BF16", "FP8"];
pub const EDGES: [(usize, usize); 10] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 4),
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 8),
    (0, 5),
    (5, 7),
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Config {
    pub preset: usize,
    pub dims: [u64; 4],
    pub dtype: usize,
    pub flash: bool,
    pub checkpoint: bool,
    pub h200: bool,
    pub remat: [bool; N],
    pub fuse: [bool; N],
    pub bypass: [bool; N],
}
impl Config {
    pub fn preset(preset: usize) -> Self {
        Self {
            preset,
            dims: [
                [2, 4096, 4096, 32],
                [4, 2048, 4096, 32],
                [16, 512, 1280, 16],
            ][preset],
            dtype: 1,
            flash: true,
            checkpoint: false,
            h200: true,
            remat: [false; N],
            fuse: [false; N],
            bypass: [false; N],
        }
    }
    pub fn capacity(self) -> u64 {
        if self.h200 { 141 } else { 80 }
    }
    pub fn estimate(self) -> Model {
        let [b, s, d, h] = self.dims;
        let t = b * s;
        let x = t * d;
        let bytes = [4, 2, 1][self.dtype];
        let peak = [67., 989., 1979.][self.dtype] * 1e12;
        let bandwidth = if self.h200 { 4.8e12 } else { 3.35e12 };
        let ridge = peak / bandwidth;
        let vit = self.preset == 2;
        let moe = self.preset == 1;
        let vocab = if vit { 14 * 14 * 3 } else { 128256 };
        let classes = if vit { 1000 } else { vocab };
        let rows = if vit { b } else { t };
        let hidden = if vit {
            4 * d
        } else if moe {
            d
        } else {
            (d * 7).div_ceil(512) * 256
        };
        let experts = if moe { 8 } else { 1 };
        let top = if moe { 2 } else { 1 };
        let router = if moe { 8 * d } else { 0 };
        let ff = if vit { 2 } else { 3 };
        let kv = if vit { h } else { (h / 4).max(1) };
        let dh = d.div_ceil(h);
        let q = h * dh;
        let packed = (h + 2 * kv) * dh;
        let scores = t * h * s;
        let norm = if vit { 2 * d } else { d };
        let mut params = [
            vocab * d,
            norm,
            d * packed,
            0,
            q * d,
            norm,
            ff * d * hidden * experts + router,
            d * classes,
            0,
        ];
        // Only shape-preserving branch ablations: alias the norm input or
        // remove the FFN term from the second residual sum.
        for i in [1, 6] {
            if self.bypass[i] {
                params[i] = 0
            }
        }
        let total = params.iter().sum::<u64>();
        let titles = [
            if vit {
                "Patch projection"
            } else {
                "Token embed"
            },
            if vit { "LayerNorm 1" } else { "RMSNorm 1" },
            "QKV projection",
            if self.flash { "FlashAttention" } else { "SDPA" },
            "Out projection",
            "Residual + norm",
            if vit {
                "GELU MLP"
            } else if moe {
                "Top-2 MoE"
            } else {
                "SwiGLU MLP"
            },
            if vit { "CLS head + CE" } else { "LM head + CE" },
            "AdamW step",
        ];
        let kinds = [
            if vit { "CONV" } else { "GATHER" },
            "NORM",
            "GEMM",
            if vit { "MHA" } else { "GQA" },
            "GEMM",
            "ADD",
            if moe { "ROUTE" } else { "FFN" },
            "LOSS",
            "UPDATE",
        ];
        // Softmax: max/subtract/exp/sum/div; RMS: square/reduce/scale/gain.
        let mut forward = [
            if vit { 2 * t * params[0] } else { 0 },
            4 * x,
            2 * t * params[2],
            4 * scores * dh + 5 * scores,
            2 * t * params[4],
            5 * x,
            2 * t * (top * ff * d * hidden + router) + 8 * t * top * hidden,
            x + 2 * rows * params[7] + 5 * rows * classes,
            14 * total,
        ];
        let mut backward = [
            if vit { forward[0] } else { x },
            8 * x,
            2 * forward[2],
            8 * scores * dh + 5 * scores,
            2 * forward[4],
            9 * x,
            2 * forward[6],
            x + 4 * rows * params[7] + rows * classes,
            0,
        ];
        if self.bypass[1] {
            forward[1] = 0;
            backward[1] = 0;
        }
        if self.bypass[6] {
            forward[6] = 0;
            backward[6] = 0;
            forward[7] -= x;
            backward[7] -= x;
        }
        let output = [
            x * bytes,
            x * bytes,
            t * packed * bytes,
            t * q * bytes,
            x * bytes,
            x * bytes,
            x * bytes,
            4,
            0,
        ];
        let mut saved = output;
        saved[3] += if self.flash {
            4 * t * h
        } else {
            scores * bytes
        };
        saved[5] += x * bytes;
        saved[6] += t * top * hidden * (ff - 1) * bytes;
        saved[7] += rows * classes * bytes;
        // FP32 moments and (for low precision) master weights. Gradients follow storage dtype.
        let state = if bytes == 4 { 8 } else { 12 };
        let mut memory = [total * bytes, total * bytes, total * state, 0];
        let mut useful = 0;
        let mut ms = 0.;
        let nodes = std::array::from_fn(|i| {
            let weights = params[i] * bytes;
            let opt = i == 8;
            let bypass = matches!(i, 1 | 6) && self.bypass[i];
            let ckpt = !opt && !bypass && (self.checkpoint ^ self.remat[i]);
            // Rematerialization still needs the original minibatch.
            let active = if ckpt && i == 0 {
                if vit { t * vocab * bytes } else { 4 * t }
            } else if ckpt || bypass {
                0
            } else {
                saved[i]
            };
            memory[3] += active;
            let training = forward[i] + backward[i];
            if !opt {
                useful += training;
            }
            let flops = training + if ckpt { forward[i] } else { 0 };
            let input = match i {
                0 => {
                    if vit {
                        t * vocab * bytes
                    } else {
                        t * 4
                    }
                }
                7 if self.bypass[6] => x * bytes,
                5 | 7 => 2 * x * bytes,
                _ => output[i - 1],
            };
            // Streaming roofline: read inputs and weights, write results; materialized
            // attention scores cross HBM on both sides of softmax and its derivative.
            let passes = if self.fuse[i] { 0 } else { 2 * output[i] };
            let fwd = input
                + weights
                + output[i]
                + passes
                + if i == 3 && !self.flash {
                    4 * bytes * scores
                } else {
                    0
                };
            let traffic = if bypass {
                0
            } else if opt {
                total * (2 * state + 2 * bytes + if self.fuse[i] { 0 } else { 8 })
            } else {
                (3 + u64::from(ckpt)) * fwd + 2 * active
            };
            let intensity = flops as f64 / traffic.max(1) as f64;
            let time = 1000.
                * (flops as f64 / if opt { 67e12 } else { peak }).max(traffic as f64 / bandwidth);
            ms += time;
            Node {
                title: titles[i],
                kind: if bypass { "BYPASS" } else { kinds[i] },
                params: params[i],
                weights,
                active,
                output: if i == 6 && bypass { 0 } else { output[i] },
                flops,
                forward: forward[i],
                backward: backward[i],
                traffic,
                intensity,
                ridge: if opt { 67e12 / bandwidth } else { ridge },
                ms: time,
                ckpt,
            }
        });
        Model {
            nodes,
            memory,
            ms,
            useful,
            mfu: 100. * useful as f64 / (peak * ms / 1000.),
            cfg: self,
            kv,
            dh,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub title: &'static str,
    pub kind: &'static str,
    pub params: u64,
    pub weights: u64,
    pub active: u64,
    pub output: u64,
    pub flops: u64,
    pub forward: u64,
    pub backward: u64,
    pub traffic: u64,
    pub intensity: f64,
    pub ridge: f64,
    pub ms: f64,
    pub ckpt: bool,
}
impl Node {
    pub fn hbm(self) -> bool {
        self.intensity < self.ridge
    }
}
pub struct Model {
    pub cfg: Config,
    pub nodes: [Node; N],
    pub memory: [u64; 4],
    pub ms: f64,
    pub useful: u64,
    pub mfu: f64,
    kv: u64,
    dh: u64,
}
impl Model {
    pub(crate) fn updated_params(&self) -> u64 {
        self.nodes.iter().map(|n| n.params).sum()
    }
    pub fn shape(&self, i: usize) -> String {
        let [b, s, d, h] = self.cfg.dims;
        match i {
            2 => format!("[{b}, {}, {s}, {}]", h + 2 * self.kv, self.dh),
            3 => format!("[{b}, {h}, {s}, {}]", self.dh),
            7 => "[]  FP32 scalar".into(),
            8 => format!("{} params", params(self.updated_params())),
            _ => format!("[{b}, {s}, {d}]"),
        }
    }
    pub fn gb(&self) -> f64 {
        self.memory.iter().sum::<u64>() as f64 / 1e9
    }
}

pub(crate) fn bytes(n: u64) -> String {
    let v = n as f64;
    match n {
        0..1000 => format!("{n} B"),
        1000..1_000_000 => format!("{:.1} KB", v / 1e3),
        1_000_000..1_000_000_000 => format!("{:.1} MB", v / 1e6),
        1_000_000_000..1_000_000_000_000 => format!("{:.2} GB", v / 1e9),
        _ => format!("{:.2} TB", v / 1e12),
    }
}
pub(crate) fn params(n: u64) -> String {
    let v = n as f64;
    match n {
        0..1000 => n.to_string(),
        1000..1_000_000 => format!("{:.1}K", v / 1e3),
        1_000_000..1_000_000_000 => format!("{:.1}M", v / 1e6),
        _ => format!("{:.2}B", v / 1e9),
    }
}
pub(crate) fn flops(n: u64) -> String {
    let v = n as f64;
    match n {
        0 => "0 TF".into(),
        1..1_000_000_000 => format!("{:.1} MF", v / 1e6),
        1_000_000_000..1_000_000_000_000 => format!("{:.1} GF", v / 1e9),
        1_000_000_000_000..1_000_000_000_000_000 => format!("{:.2} TF", v / 1e12),
        _ => format!("{:.2} PF", v / 1e15),
    }
}
impl Model {
    pub(crate) fn severe(&self, i: usize) -> bool {
        let n = self.nodes[i];
        n.hbm() && (n.ms > self.ms * 0.30 || n.active > self.memory[3] / 4)
    }
}
#[test]
fn decimal_si() {
    assert_eq!(bytes(100_663_296), "100.7 MB");
    assert_eq!(bytes(1_250_000_000), "1.25 GB");
    assert_eq!(params(402_685_952), "402.7M");
    let m = Config::preset(0).estimate();
    assert_eq!(m.shape(8), "1.27B params");
    assert_eq!(flops(m.nodes[3].flops), "1.66 TF");
}
