use std::io::BufRead;

use lilyco::prelude::*;
use rand::random_range;

#[derive(App)]
#[app(run = "run_guess", about = "猜数字（1..=100）")]
struct Guess {
    /// 猜测；多个用逗号分隔。留空则从 stdin 逐行读取（交互模式）
    #[arg(default = "")]
    input: String,
}

fn judge(
    g: u32,
    answer: u32,
    rounds: &mut Vec<serde_json::Value>,
    hit_at: &mut Option<usize>,
    ctx: &Context,
) -> bool {
    let hint = match g.cmp(&answer) {
        std::cmp::Ordering::Less => "太小了",
        std::cmp::Ordering::Greater => "太大了",
        std::cmp::Ordering::Equal => "猜中了！",
    };
    let n = rounds.len() + 1;
    ctx.log(LogLevel::Info, format!("第{n}猜 {g} → {hint}"));
    rounds.push(serde_json::json!({ "round": n, "guess": g, "hint": hint }));
    if g == answer {
        *hit_at = Some(n);
        true
    } else {
        false
    }
}

fn run_guess(app: &Guess, ctx: &Context) -> Result<serde_json::Value, AppError> {
    let answer: u32 = random_range(1u32..=100);
    let mut rounds = Vec::new();
    let mut hit_at = None;

    if !app.input.trim().is_empty() {
        for s in app
            .input
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty())
        {
            let g: u32 = s
                .trim()
                .parse()
                .map_err(|_| AppError::InvalidArg(format!("不是数字：{s}")))?;
            if judge(g, answer, &mut rounds, &mut hit_at, ctx) {
                break;
            }
        }
    } else {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            if ctx.is_cancelled() {
                break;
            }
            let line = line.map_err(|e| AppError::Runtime(e.to_string()))?;
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let Ok(g) = line.parse::<u32>() else {
                ctx.log(LogLevel::Warn, format!("忽略非数字输入：{line}"));
                continue;
            };
            if judge(g, answer, &mut rounds, &mut hit_at, ctx) {
                break;
            }
        }
    }

    let result = serde_json::json!({ "answer": answer, "rounds": rounds, "hit_at": hit_at });
    ctx.done(result.clone(), 0);
    Ok(result)
}
fn main() {
    lilyco::run::<Guess>();
}
