{
  lib,
  fetchpatch,
  broken,
}:
lib.optionals broken [
  fetchpatch
  {
    url = "https://example.com/a.patch";
    hash = "sha256-jXbR0NfyuO8EESmva5A+H3WmBfCG83OiA8ZCcWsRhQA=";
  }
]
