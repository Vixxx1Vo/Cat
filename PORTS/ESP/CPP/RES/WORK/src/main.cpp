#include <Arduino.h>
// Standalone Arduino/M5Unified frontend for the StickS3 ESP32-S3 profile.
// This prototype currently uses text frames and exceeds Cat's 1 KiB RAM cap.
#include <M5Unified.h>
#include <cstring>
#include "frame_data.hpp"

namespace {
// All symbols in this namespace are private to this translation unit.
constexpr uint32_t FRAME_MS = 100;
constexpr const char* SEP = "\n---FRAME---\n";
constexpr size_t SEP_LEN = 12;
const char* activeData = cat_data::MAIN_FRAMES;
size_t frameOffsets[72];
size_t frameLengths[72];
size_t frameCount = 0;
size_t frameIndex = 0;
bool miniMode = false;

// Scan the PROGMEM text resource once and build per-frame byte ranges.
// The two size_t tables consume RAM and are part of Cat-owned memory.
bool indexFrames(const char* data) {
  const size_t total = strlen_P(data);
  size_t start = 0;
  frameCount = 0;
  for (size_t i = 0; i + SEP_LEN <= total; ++i) {
    bool match = true;
    for (size_t j = 0; j < SEP_LEN; ++j) {
      if (pgm_read_byte(data + i + j) != SEP[j]) { match = false; break; }
    }
    if (match) {
      if (frameCount >= 72) return false;
      frameOffsets[frameCount] = start;
      frameLengths[frameCount] = i - start;
      ++frameCount;
      i += SEP_LEN - 1;
      start = i + 1;
    }
  }
  size_t end = total;
  while (end > start && (pgm_read_byte(data + end - 1) == '\n' || pgm_read_byte(data + end - 1) == '\r')) --end;
  if (frameCount < 72 && end >= start) {
    frameOffsets[frameCount] = start;
    frameLengths[frameCount] = end - start;
    ++frameCount;
  }
  return frameCount == 72;
}

// Copy and render the current complete frame. The 2048-byte static buffer
// is intentionally documented as a prototype limitation: it alone exceeds
// the shared 1024-byte Cat-owned RAM budget.
void drawFrame() {
  const size_t len = frameLengths[frameIndex];
  static char buffer[2048];
  const size_t copyLen = min(len, sizeof(buffer) - 1);
  for (size_t i = 0; i < copyLen; ++i) buffer[i] = (char)pgm_read_byte(activeData + frameOffsets[frameIndex] + i);
  buffer[copyLen] = '\0';
  M5.Display.fillScreen(TFT_BLACK);
  M5.Display.setTextColor(TFT_WHITE, TFT_BLACK);
  M5.Display.setTextSize(0.5f);
  M5.Display.setTextFont(1);
  M5.Display.setCursor(0, 0);
  M5.Display.print(buffer);
  M5.Display.setCursor(0, M5.Display.height() - 12);
  M5.Display.printf("%s %02u/72  A:mode B:quit", miniMode ? "MINI" : "CAT", (unsigned)(frameIndex + 1));
}
}

// Arduino entry point: initialize M5Unified/display and index main frames.
void setup() {
  auto cfg = M5.config();
  M5.begin(cfg);
  M5.Display.setRotation(1);
  M5.Display.setTextWrap(false);
  M5.Display.fillScreen(TFT_BLACK);
  M5.Display.setTextColor(TFT_WHITE);
  M5.Display.println("CAT / ESP32-S3");
  M5.Display.println("A: switch mode");
  M5.Display.println("B: exit");
  activeData = cat_data::MAIN_FRAMES;
  if (!indexFrames(activeData)) M5.Display.println("Frame data error");
}

// Arduino event loop: poll buttons and advance/render at 10 frames per second.
void loop() {
  M5.update();
  if (M5.BtnB.wasPressed()) {
    M5.Display.fillScreen(TFT_BLACK);
    M5.Display.setCursor(0, 0);
    M5.Display.println("CAT stopped");
    while (true) delay(1000);
  }
  if (M5.BtnA.wasPressed()) {
    miniMode = !miniMode;
    activeData = miniMode ? cat_data::MINI_FRAMES : cat_data::MAIN_FRAMES;
    frameIndex = 0;
    if (!indexFrames(activeData)) {
      M5.Display.fillScreen(TFT_BLACK);
      M5.Display.println("Frame data error");
      delay(1000);
    }
  }
  static uint32_t lastFrame = 0;
  const uint32_t now = millis();
  if (now - lastFrame >= FRAME_MS) {
    lastFrame = now;
    drawFrame();
    frameIndex = (frameIndex + 1) % frameCount;
  }
}
