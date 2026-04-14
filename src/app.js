// Wait for Tauri IPC to be available
document.addEventListener("DOMContentLoaded", () => {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;

  // ── State ──────────────────────────────────────────
  let selectedFilePath = null;
  let currentSubtitles = [];
  let srtContent = "";
  let isProcessing = false;

  // ── DOM elements ───────────────────────────────────
  const dropZone = document.getElementById("drop-zone");
  const fileInfo = document.getElementById("file-info");
  const fileName = document.getElementById("file-name");
  const clearFileBtn = document.getElementById("clear-file");

  const whisperModelSelect = document.getElementById("whisper-model");
  const downloadModelBtn = document.getElementById("download-model-btn");
  const modelDownloadProgress = document.getElementById("model-download-progress");
  const sourceLangSelect = document.getElementById("source-language");
  const targetLangSelect = document.getElementById("target-language");
  const ollamaModelSelect = document.getElementById("ollama-model");
  const ollamaModelGroup = document.getElementById("ollama-model-group");

  const startBtn = document.getElementById("start-btn");
  const progressSection = document.getElementById("progress-section");
  const progressFill = document.getElementById("progress-fill");
  const progressText = document.getElementById("progress-text");

  const previewSection = document.getElementById("preview-section");
  const segmentCount = document.getElementById("segment-count");
  const srtPreview = document.getElementById("srt-preview");
  const exportBtn = document.getElementById("export-btn");
  const copyBtn = document.getElementById("copy-btn");

  const ollamaStatus = document.getElementById("ollama-status");

  // ── Initialization ─────────────────────────────────
  async function init() {
    await checkOllamaStatus();
    await loadWhisperModels();
    setupEventListeners();
    setupTauriListeners();
    updateStartButton();
    toggleOllamaModelVisibility();
  }

  async function checkOllamaStatus() {
    try {
      const running = await invoke("check_ollama");
      if (running) {
        ollamaStatus.textContent = "Ollama: Connected";
        ollamaStatus.className = "status-badge online";
        await loadOllamaModels();
      } else {
        ollamaStatus.textContent = "Ollama: Not running";
        ollamaStatus.className = "status-badge offline";
      }
    } catch {
      ollamaStatus.textContent = "Ollama: Not running";
      ollamaStatus.className = "status-badge offline";
    }
  }

  async function loadWhisperModels() {
    try {
      const models = await invoke("list_whisper_models");
      whisperModelSelect.innerHTML = "";
      models.forEach((m) => {
        const opt = document.createElement("option");
        opt.value = m.name;
        opt.textContent = `${m.name} (${m.size})${m.downloaded ? " \u2713" : ""}`;
        opt.dataset.downloaded = m.downloaded;
        whisperModelSelect.appendChild(opt);
      });
      updateDownloadButton();
    } catch (e) {
      whisperModelSelect.innerHTML = '<option value="" disabled>Error loading models</option>';
    }
  }

  async function loadOllamaModels() {
    try {
      const models = await invoke("list_ollama_models");
      ollamaModelSelect.innerHTML = "";
      if (models.length === 0) {
        ollamaModelSelect.innerHTML = '<option value="" disabled>No models installed</option>';
        return;
      }
      models.forEach((name) => {
        const opt = document.createElement("option");
        opt.value = name;
        opt.textContent = name;
        ollamaModelSelect.appendChild(opt);
      });
    } catch {
      ollamaModelSelect.innerHTML = '<option value="" disabled>Cannot reach Ollama</option>';
    }
  }

  // ── Event listeners ────────────────────────────────
  function setupEventListeners() {
    dropZone.addEventListener("click", pickFile);
    dropZone.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") pickFile();
    });

    clearFileBtn.addEventListener("click", clearFile);
    downloadModelBtn.addEventListener("click", downloadSelectedModel);
    whisperModelSelect.addEventListener("change", updateDownloadButton);
    targetLangSelect.addEventListener("change", () => {
      toggleOllamaModelVisibility();
      updateStartButton();
    });
    startBtn.addEventListener("click", startProcessing);
    exportBtn.addEventListener("click", exportSrt);
    copyBtn.addEventListener("click", copySrt);
  }

  function setupTauriListeners() {
    listen("progress", (event) => {
      const { stage, progress, message } = event.payload;
      showProgress(progress, message);
    });

    listen("download-progress", (event) => {
      const { progress, message } = event.payload;
      const fill = modelDownloadProgress.querySelector(".mini-progress-fill");
      const text = modelDownloadProgress.querySelector(".mini-progress-text");
      fill.style.width = `${progress}%`;
      text.textContent = message;

      if (progress >= 100) {
        setTimeout(() => {
          modelDownloadProgress.classList.add("hidden");
          loadWhisperModels();
        }, 500);
      }
    });
  }

  // ── File picking ───────────────────────────────────
  async function pickFile() {
    if (isProcessing) return;
    try {
      const path = await invoke("pick_media_file");
      if (path) {
        selectedFilePath = path;
        const parts = path.replace(/\\/g, "/").split("/");
        fileName.textContent = parts[parts.length - 1];
        dropZone.classList.add("hidden");
        fileInfo.classList.remove("hidden");
        updateStartButton();
      }
    } catch (e) {
      console.error("File pick error:", e);
    }
  }

  function clearFile() {
    selectedFilePath = null;
    dropZone.classList.remove("hidden");
    fileInfo.classList.add("hidden");
    previewSection.classList.add("hidden");
    updateStartButton();
  }

  // ── Model management ───────────────────────────────
  function updateDownloadButton() {
    const selected = whisperModelSelect.selectedOptions[0];
    if (!selected) {
      downloadModelBtn.disabled = true;
      downloadModelBtn.textContent = "Download";
      return;
    }
    const downloaded = selected.dataset.downloaded === "true";
    downloadModelBtn.disabled = downloaded;
    downloadModelBtn.textContent = downloaded ? "Ready" : "Download";
    updateStartButton();
  }

  async function downloadSelectedModel() {
    const modelName = whisperModelSelect.value;
    if (!modelName) return;

    downloadModelBtn.disabled = true;
    downloadModelBtn.textContent = "Downloading...";
    modelDownloadProgress.classList.remove("hidden");

    try {
      await invoke("download_whisper_model", { modelName });
      await loadWhisperModels();
    } catch (e) {
      alert("Download failed: " + e);
      modelDownloadProgress.classList.add("hidden");
      updateDownloadButton();
    }
  }

  // ── Visibility toggles ────────────────────────────
  function toggleOllamaModelVisibility() {
    const needsTranslation = targetLangSelect.value !== "";
    ollamaModelGroup.classList.toggle("hidden", !needsTranslation);
  }

  function updateStartButton() {
    const hasFile = !!selectedFilePath;
    const selected = whisperModelSelect.selectedOptions[0];
    const modelReady = selected && selected.dataset.downloaded === "true";
    const needsTranslation = targetLangSelect.value !== "";
    const ollamaOk = !needsTranslation || ollamaModelSelect.value;

    startBtn.disabled = !hasFile || !modelReady || !ollamaOk || isProcessing;
  }

  // ── Processing ─────────────────────────────────────
  async function startProcessing() {
    if (isProcessing) return;
    isProcessing = true;
    updateStartButton();
    startBtn.textContent = "Processing...";

    progressSection.classList.remove("hidden");
    previewSection.classList.add("hidden");
    showProgress(0, "Starting...");

    try {
      const lang = sourceLangSelect.value;
      const subtitles = await invoke("transcribe_file", {
        filePath: selectedFilePath,
        modelName: whisperModelSelect.value,
        language: lang === "auto" ? null : lang,
      });

      currentSubtitles = subtitles;

      if (targetLangSelect.value) {
        showProgress(0, "Starting translation...");
        const srcOpt = sourceLangSelect.selectedOptions[0];
        const tgtOpt = targetLangSelect.selectedOptions[0];
        const translated = await invoke("translate_subtitles", {
          subtitles: currentSubtitles,
          sourceLang: sourceLangSelect.value === "auto" ? "auto-detected" : srcOpt.textContent.trim(),
          sourceCode: sourceLangSelect.value,
          targetLang: tgtOpt.textContent.trim(),
          targetCode: targetLangSelect.value,
          ollamaModel: ollamaModelSelect.value,
        });
        currentSubtitles = translated;
      }

      srtContent = await invoke("format_srt", { subtitles: currentSubtitles });

      srtPreview.textContent = srtContent;
      segmentCount.textContent = `${currentSubtitles.length} segments`;
      previewSection.classList.remove("hidden");
      showProgress(100, "Done!");
    } catch (e) {
      showProgress(0, "Error: " + e);
      console.error("Processing error:", e);
    } finally {
      isProcessing = false;
      startBtn.innerHTML = '<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="5 3 19 12 5 21 5 3" /></svg> Generate Subtitles';
      updateStartButton();
    }
  }

  // ── Export / Copy ──────────────────────────────────
  async function exportSrt() {
    try {
      const path = await invoke("pick_save_path");
      if (path) {
        await invoke("export_srt", { path, content: srtContent });
        alert("SRT file saved successfully!");
      }
    } catch (e) {
      alert("Export failed: " + e);
    }
  }

  async function copySrt() {
    try {
      await navigator.clipboard.writeText(srtContent);
      copyBtn.textContent = "Copied!";
      setTimeout(() => {
        copyBtn.textContent = "Copy to Clipboard";
      }, 2000);
    } catch {
      const ta = document.createElement("textarea");
      ta.value = srtContent;
      document.body.appendChild(ta);
      ta.select();
      document.execCommand("copy");
      document.body.removeChild(ta);
      copyBtn.textContent = "Copied!";
      setTimeout(() => {
        copyBtn.textContent = "Copy to Clipboard";
      }, 2000);
    }
  }

  // ── UI helpers ─────────────────────────────────────
  function showProgress(percent, message) {
    progressFill.style.width = `${percent}%`;
    progressText.textContent = message;
  }

  // ── Start ──────────────────────────────────────────
  init();
});
