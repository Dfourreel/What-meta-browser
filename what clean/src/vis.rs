use std::f32::consts::PI;

pub const BANDS: usize = 20;
pub const SIZE: usize = 1024;

fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * PI / len as f32;
        let (wr, wi) = (ang.cos(), ang.sin());
        let half = len / 2;
        let mut i = 0;
        while i < n {
            let (mut cr, mut ci) = (1.0f32, 0.0f32);
            for k in 0..half {
                let (a, b) = (i + k, i + k + half);
                let br = re[b] * cr - im[b] * ci;
                let bi = re[b] * ci + im[b] * cr;
                re[b] = re[a] - br;
                im[b] = im[a] - bi;
                re[a] += br;
                im[a] += bi;
                let t = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = t;
            }
            i += len;
        }
        len <<= 1;
    }
}

pub fn levels(samples: &[f32], rate: u32) -> [f32; BANDS] {
    let mut out = [0f32; BANDS];
    if samples.len() < SIZE || rate == 0 {
        return out;
    }
    let src = &samples[samples.len() - SIZE..];
    let mut re = vec![0f32; SIZE];
    let mut im = vec![0f32; SIZE];
    for (i, s) in src.iter().enumerate() {
        let w = 0.5 - 0.5 * (2.0 * PI * i as f32 / (SIZE - 1) as f32).cos();
        re[i] = if s.is_finite() { *s * w } else { 0.0 };
    }
    fft(&mut re, &mut im);
    let half = SIZE / 2;
    let bin_hz = rate as f32 / SIZE as f32;
    let lo = 45f32;
    let hi = (rate as f32 / 2.0).min(16_000.0);
    for (b, slot) in out.iter_mut().enumerate() {
        let f0 = lo * (hi / lo).powf(b as f32 / BANDS as f32);
        let f1 = lo * (hi / lo).powf((b + 1) as f32 / BANDS as f32);
        let mut i0 = (f0 / bin_hz).floor() as usize;
        let mut i1 = (f1 / bin_hz).ceil() as usize;
        i0 = i0.clamp(1, half - 1);
        i1 = i1.clamp(i0 + 1, half);
        let mut peak = 0f32;
        for k in i0..i1 {
            let m = (re[k] * re[k] + im[k] * im[k]).sqrt() * 4.0 / SIZE as f32;
            if m > peak {
                peak = m;
            }
        }
        let db = 20.0 * (peak + 1e-9).log10();
        let tilt = 1.5 * b as f32 / BANDS as f32 * 6.0;
        *slot = ((db + tilt + 66.0) / 54.0).clamp(0.0, 1.0);
    }
    out
}

pub fn smooth(prev: &mut [f32; BANDS], now: &[f32; BANDS]) -> Vec<u8> {
    let mut out = Vec::with_capacity(BANDS);
    for (p, n) in prev.iter_mut().zip(now.iter()) {
        *p = if *n > *p {
            *p + (*n - *p) * 0.75
        } else {
            (*p * 0.86).max(*n)
        };
        out.push((*p * 100.0).round().clamp(0.0, 100.0) as u8);
    }
    out
}
