# Lizenzen der enthaltenen Programme und Modelle

Der Code in diesem Repo steht unter der [MIT-Lizenz](LICENSE). Programme und Modelle werden von den Originalquellen geladen, und jede Datei wird per SHA-256 geprüft. Kolk ist ein eigenes Projekt und gehört nicht zu OpenCode oder Anomaly.

| Teil | Lizenz | Quelle |
|---|---|---|
| llama.cpp 1.3.0 | MIT | https://github.com/ggml-org/llama.cpp |
| NVIDIA-CUDA-Laufzeit (liegt dem llama.cpp-Release bei) | NVIDIA CUDA EULA | https://docs.nvidia.com/cuda/eula/ |
| Microsoft Visual C++ Laufzeit | Microsoft-Lizenz für weitergebbare Dateien | https://pypi.org/project/msvc-runtime/ |
| Rust-Pakete in Kolk.exe, darunter tao, wry und der WebView2-Lader von Microsoft | meist MIT oder Apache 2.0, alle Texte in [RUST-LIZENZEN.txt](programm/RUST-LIZENZEN.txt) | https://crates.io |
| OpenCode 2.7.0 | MIT | https://github.com/anomalyco/opencode |
| OpenCode Desktop 2.7.0, unverändert | MIT, weitere Hinweise liegen in `THIRD_PARTY_NOTICES.md` im Programmordner | https://github.com/anomalyco/opencode |
| Browser von OpenCode Desktop 158.0.7.77 (Chromium Embedded Framework) | BSD, alle Texte liegen als `LICENSE.txt` und `CREDITS.html` dabei | https://github.com/chromiumembedded/cef |
| PDF.js 6.5.438 (Mozilla, liest PDF in Kolk Code) | Apache 2.0, Text liegt in `opencode/office/` | https://github.com/mozilla/pdf.js |
| Muse Glimmer 1.5 30B (Meta) | Apache 2.0, dazu Metas Nutzungsrichtlinie | https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B |
| Qwen4 35B-A3B (Alibaba) | Apache 2.0 | https://huggingface.co/Qwen/Qwen4-35B-A3B |
| MiniCPM5 15B-A2.5B (OpenBMB) | Apache 2.0 | https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B |
| Nemotron 3.5 Bolt E4B (NVIDIA) | OpenMDW 1.1 | https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Bolt-E4B-BF16 |

Die verkleinerten Fassungen stammen von ISTA-DASLab, Unsloth und OpenBMB, über Ollama auch von batiai, lapo, Meta und NVIDIA. Die genauen Links stehen in `manifest.json`.
