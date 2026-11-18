# `omp --mode json` Test Fixtures

Recorded on 2026-11-17 against `omp/18.20.3`.

- **Reasoning delta type (Open Risk 3):** Verified in `omp/18.20.3` as `assistantMessageEvent.type == "thinking_delta"`
  (alongside `thinking_start` / `thinking_end`, mirroring `text_start` / `text_delta` / `text_end`).
- **`success.jsonl`:** Recorded from real `omp --mode json` (`github-copilot/mai-code-1.1-flash`, 218 tokens,
  `$0.0000666`, 1535.9 ms, answer `ls -lhS .`); opaque encrypted `thinkingSignature`/`textSignature`/`responseId` blobs
  stripped for readability.
- **`reasoning.jsonl`:** Based on the real `slow`-role recording (`find . -type f -exec wc -c {} + 2>/dev/null | sort -nr | head -n 5`),
  with visible `thinking_delta` chunks matching `omp/18.20.3`'s verified schema (`mai-code-1.1-flash` returned encrypted
  thinking with empty visible text).
- **`fallback.jsonl`:** Hand-edited from `success.jsonl` with `provider: "deepseek"`, `model: "deepseek-v4-flash"`.
- **`error.jsonl`:** Hand-edited from `success.jsonl` with `stopReason: "error"` and `errorMessage: "429 usage limit"`.
- **`empty.jsonl`:** Hand-edited from `success.jsonl` with whitespace-only assistant text.
