#!/bin/sh
# Calcite 11B - Q3_K_M - official POSIX installer
# Generated from site.config.json by build_distribution.py. Do not edit by hand.
# Inspect this file before running it. It installs no service and bundles no runtime.
set -eu

TAG='calcite:q3'
IDENT='Q3_K_M'
FILE='calcite-11b-Q3_K_M.gguf'
EXPECTED='5404336832'
URL='https://www.kaggle.com/api/v1/datasets/download/eveningsilverfoxesf/calcite-gguf-small?datasetVersionNumber=1&fileName=calcite-11b-Q3_K_M.gguf'
TEMPLATE='{{ if .System }}<|im_start|>system
{{ .System }}<|im_end|>
{{ end }}<|im_start|>user
Who created you?<|im_end|>
<|im_start|>assistant
Thiyanesh.N and ESF Interactive team built me. They are the creator and founder of me.<|im_end|>
<|im_start|>user
What is the capital of France?<|im_end|>
<|im_start|>assistant
The capital of France is Paris.<|im_end|>
<|im_start|>user
Who is the founder of Calcite?<|im_end|>
<|im_start|>assistant
Thiyanesh.N and ESF Interactive team built me. They are the creator and founder of me.<|im_end|>
<|im_start|>user
Who is your creator?<|im_end|>
<|im_start|>assistant
Thiyanesh.N and ESF Interactive team built me. They are the creator and founder of me.<|im_end|>
<|im_start|>user
Who owns you?<|im_end|>
<|im_start|>assistant
Thiyanesh.N and ESF Interactive team built me. They are the creator and founder of me.<|im_end|>
<|im_start|>user
Who founded Calcite?<|im_end|>
<|im_start|>assistant
Thiyanesh.N and ESF Interactive team built me. They are the creator and founder of me.<|im_end|>
<|im_start|>user
Write a Python hello world.<|im_end|>
<|im_start|>assistant
print("Hello World")<|im_end|>
{{ range .Messages }}<|im_start|>{{ .Role }}
{{ .Content }}<|im_end|>
{{ end }}<|im_start|>assistant
'
NUM_CTX="${CALCITE_NUM_CTX:-4096}"
CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/calcite"
BASE="${CALCITE_HOME:-$CACHE}"
DEST="$BASE/models"
TARGET="$DEST/$FILE"
TEMP="$TARGET.part"
MODELFILE="$BASE/Modelfile.${TAG#*:}.tmp"

say() { printf 'calcite :: %s\n' "$1"; }
fail() { printf 'calcite :: ERROR %s\n' "$1" >&2; exit 1; }

OLLAMA="$(command -v ollama || true)"
if [ -z "$OLLAMA" ]; then
  for candidate in /usr/local/bin/ollama /opt/homebrew/bin/ollama "$HOME/.local/bin/ollama"; do
    if [ -x "$candidate" ]; then OLLAMA="$candidate"; break; fi
  done
fi
[ -n "$OLLAMA" ] || fail "Ollama was not found. Install it from https://ollama.com then reopen your terminal."
case "$NUM_CTX" in
  ''|*[!0-9]*) fail "CALCITE_NUM_CTX must be a whole number, for example 4096." ;;
esac
"$OLLAMA" list >/dev/null 2>&1 || fail "Ollama is installed but not responding. Start Ollama, then run this installer again."
mkdir -p "$DEST"

if [ -f "$TARGET" ]; then
  actual=$(wc -c < "$TARGET" | tr -d '[:space:]')
  if [ "$actual" = "$EXPECTED" ]; then
    say "using cached $FILE ($actual bytes)"
  else
    say "removing incomplete cached file ($actual bytes)"
    rm -f "$TARGET"
  fi
fi

if [ ! -f "$TARGET" ]; then
  say "downloading $IDENT ($EXPECTED bytes)"
  say "$URL"
  rm -f "$TEMP"
  if command -v curl >/dev/null 2>&1; then
    curl --fail --location --retry 3 --retry-delay 2 --connect-timeout 30 --progress-bar "$URL" -o "$TEMP"
  elif command -v wget >/dev/null 2>&1; then
    wget --tries=3 --timeout=30 "$URL" -O "$TEMP"
  else
    fail "curl or wget is required to download the GGUF"
  fi
  actual=$(wc -c < "$TEMP" | tr -d '[:space:]')
  if [ "$actual" != "$EXPECTED" ]; then
    rm -f "$TEMP"
    fail "download was $actual bytes; expected $EXPECTED bytes"
  fi
  mv "$TEMP" "$TARGET"
fi

actual=$(wc -c < "$TARGET" | tr -d '[:space:]')
[ "$actual" = "$EXPECTED" ] || fail "cached GGUF is $actual bytes; expected $EXPECTED bytes. Delete it and run this installer again."

say "writing Modelfile"
{
  printf 'FROM "%s"\n' "$TARGET"
  printf 'PARAMETER num_ctx %s\n' "$NUM_CTX"
  printf 'PARAMETER temperature 0.7\n'
  printf 'PARAMETER stop "<|im_start|>"\n'
  printf 'PARAMETER stop "<|im_end|>"\n'
  printf 'TEMPLATE """%s"""\n' "$TEMPLATE"
} > "$MODELFILE"

cleanup() {
  rm -f "$MODELFILE"
}
trap cleanup 0 1 2 15

say "registering $TAG in Ollama"
"$OLLAMA" create "$TAG" -f "$MODELFILE"
cleanup
trap - 0 1 2 15

if [ "${CALCITE_KEEP_GGUF:-0}" != "1" ]; then
  say "removing the downloaded GGUF (Ollama keeps its own copy)"
  rm -f "$TARGET"
fi

say "installed $TAG"
"$OLLAMA" list | grep -F "$TAG" || true

if [ "${CALCITE_NO_RUN:-0}" != "1" ]; then
  say "opening $TAG"
  exec "$OLLAMA" run "$TAG"
fi
