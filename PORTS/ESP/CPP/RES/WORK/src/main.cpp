#include <Arduino.h>
#include <M5Unified.h>
#include <LittleFS.h>

// ESP32-S3 / StickS3: text assets are separate LittleFS files.
// No animation frames are compiled into this source file.
namespace {
constexpr uint32_t FRAME_MS = 100;
constexpr char SEP[] = "\n---FRAME---\n";
constexpr size_t SEP_LEN = sizeof(SEP) - 1;
enum class Stage : uint8_t { MODE, RAM, READY, RUNNING, EXIT };
Stage stage = Stage::MODE;
uint8_t modeChoice = 0; // 0 Main, 1 Mini
uint8_t ramChoice = 1;  // 0 = 1024 KB ceiling, 1 = 24 KB ceiling
size_t frameOffset = 0;
size_t resourceLength = 0;
uint32_t lastFrame = 0;
bool fsReady = false;
File animationFile;
char rowBuffer[64];

void appendLog(const char* message) {
  if (!fsReady) return;
  File f = LittleFS.open("/CRUSH.log", "a");
  if (!f) return;
  if (f.size() > 4096) {
    f.close(); LittleFS.remove("/CRUSH.log");
    f = LittleFS.open("/CRUSH.log", "w");
  }
  if (f) { f.println(message); f.close(); }
}

void startupCrashCheck() {
  if (!fsReady) return;
  if (LittleFS.exists("/CAT.RUN")) {
    appendLog("Previous session ended unexpectedly.");
    LittleFS.remove("/CAT.RUN");
  }
  File marker = LittleFS.open("/CAT.RUN", "w");
  if (marker) { marker.println("running"); marker.close(); }
  appendLog("Session started.");
}

bool readNextFrame(File& data, size_t total, size_t offset,
                   size_t& begin, size_t& length, size_t& nextOffset) {
  if (offset >= total || !data.seek(offset)) return false;
  for (size_t i = offset; i + SEP_LEN <= total; ++i) {
    if (!data.seek(i)) return false;
    bool match = true;
    for (size_t j = 0; j < SEP_LEN; ++j) {
      if (data.read() != (uint8_t)SEP[j]) { match = false; break; }
    }
    if (match) {
      begin = offset;
      length = i - offset;
      nextOffset = i + SEP_LEN;
      return true;
    }
  }
  size_t end = total;
  while (end > offset) {
    if (!data.seek(end - 1)) return false;
    int ch = data.read();
    if (ch != '\n' && ch != '\r') break;
    --end;
  }
  begin = offset;
  length = end - offset;
  nextOffset = 0;
  return length > 0;
}

void footer() {
  const int y = M5.Display.height() - 13;
  M5.Display.fillRect(0, y, M5.Display.width(), 13, TFT_WHITE);
  M5.Display.setTextColor(TFT_BLACK, TFT_WHITE);
  M5.Display.setCursor(1, y + 2);
  M5.Display.print(" C   ENTER   Q   R ");
  M5.Display.setTextColor(TFT_WHITE, TFT_BLACK);
}

void renderMenu() {
  M5.Display.fillScreen(TFT_BLACK);
  M5.Display.setTextColor(TFT_WHITE, TFT_BLACK);
  M5.Display.setCursor(0, 0);
  M5.Display.println("CAT / StickS3");
  if (stage == Stage::MODE) {
    M5.Display.println("ANIMATION");
    M5.Display.printf("%c 0 - Main\n", modeChoice == 0 ? '>' : ' ');
    M5.Display.printf("%c 1 - Mini\n", modeChoice == 1 ? '>' : ' ');
    M5.Display.println("Enter: confirm");
  } else if (stage == Stage::RAM) {
    M5.Display.println("CAT RAM CEILING");
    M5.Display.printf("%c 0 - 1024 KB\n", ramChoice == 0 ? '>' : ' ');
    M5.Display.printf("%c 1 - 24 KB\n", ramChoice == 1 ? '>' : ' ');
    M5.Display.println("Enter: confirm");
  } else if (stage == Stage::READY) {
    M5.Display.println("READY TO RUN");
    M5.Display.printf("Mode: %s\n", modeChoice ? "Mini" : "Main");
    M5.Display.printf("RAM: %s\n", ramChoice ? "24 KB" : "1024 KB");
    M5.Display.println("R / Enter: run");
  }
  footer();
}

void changeChoice() {
  if (stage == Stage::MODE) modeChoice ^= 1;
  else if (stage == Stage::RAM) stage = Stage::MODE;
  else if (stage == Stage::READY) stage = Stage::RAM;
  renderMenu();
}
void startPlayback();

void confirmStage() {
  if (stage == Stage::MODE) stage = Stage::RAM;
  else if (stage == Stage::RAM) stage = Stage::READY;
  else if (stage == Stage::READY) { startPlayback(); return; }
  renderMenu();
}

void handleCommand(char c) {
  if (c == 'q' || c == 'Q') {
    stage = Stage::EXIT;
    if (animationFile) animationFile.close();
    if (fsReady) LittleFS.remove("/CAT.RUN");
  } else if (c == 'c' || c == 'C') changeChoice();
  else if (c == '\r' || c == '\n') confirmStage();
  else if (c == 'r' || c == 'R') {
    if (stage == Stage::READY) startPlayback();
  } else if (c == '0' || c == '1') {
    if (stage == Stage::MODE) modeChoice = (uint8_t)(c - '0');
    else if (stage == Stage::RAM) ramChoice = (uint8_t)(c - '0');
    renderMenu();
  }
}

void drawFrame() {
  size_t begin = 0, length = 0, nextOffset = 0;
  if (!animationFile || !readNextFrame(animationFile, resourceLength, frameOffset,
                                        begin, length, nextOffset)) {
    appendLog("ERR_FRAME_INDEX: invalid or truncated external animation resource");
    M5.Display.fillScreen(TFT_BLACK);
    M5.Display.setCursor(0, 0);
    if (M5.Display.width() / 6 >= 50)
      M5.Display.println("ERR_FRAME_INDEX: invalid or truncated RES/TEXT file");
    else M5.Display.println("ERR_FRAME_INDEX");
    stage = Stage::READY;
    return;
  }
  if (!animationFile.seek(begin)) {
    appendLog("ERR_RESOURCE_SEEK: could not seek to frame");
    stage = Stage::READY;
    return;
  }
  M5.Display.fillScreen(TFT_BLACK);
  M5.Display.setTextColor(TFT_WHITE, TFT_BLACK);
  M5.Display.setTextSize(1);
  const size_t maxCols = (size_t)(M5.Display.width() / 6);
  size_t used = 0, col = 0;
  int y = 0;
  for (size_t i = 0; i < length; ++i) {
    int value = animationFile.read();
    if (value < 0) { appendLog("ERR_RESOURCE_READ: short read inside frame"); stage = Stage::READY; return; }
    const char ch = (char)value;
    if (ch == '\r') continue;
    if (ch == '\n') {
      rowBuffer[used] = '\0';
      M5.Display.setCursor(0, y);
      M5.Display.print(rowBuffer);
      y += 9; used = 0; col = 0;
      if (y >= M5.Display.height() - 14) break;
    } else if (col < maxCols && used < sizeof(rowBuffer) - 1) {
      rowBuffer[used++] = ch; ++col;
    }
  }
  rowBuffer[used] = '\0';
  if (used && y < M5.Display.height() - 14) {
    M5.Display.setCursor(0, y); M5.Display.print(rowBuffer);
  }
  footer();
  frameOffset = nextOffset;
}

void startPlayback() {
  if (animationFile) animationFile.close();
  const char* path = modeChoice ? "/3Df2.txt" : "/3Df.txt";
  animationFile = LittleFS.open(path, "r");
  if (!animationFile) {
    appendLog(modeChoice ? "ERR_RESOURCE_OPEN: /3Df2.txt" : "ERR_RESOURCE_OPEN: /3Df.txt");
    M5.Display.fillScreen(TFT_BLACK);
    M5.Display.setCursor(0, 0);
    M5.Display.println("CAT ERROR: missing RES/TEXT asset");
    stage = Stage::READY;
    return;
  }
  resourceLength = animationFile.size();
  frameOffset = 0;
  stage = Stage::RUNNING;
  lastFrame = millis();
  M5.Display.fillScreen(TFT_BLACK);
}
}

void setup() {
  auto cfg = M5.config();
  M5.begin(cfg);
  M5.Display.setRotation(1);
  M5.Display.setTextWrap(false);
  fsReady = LittleFS.begin(false);
  if (!fsReady) Serial.println("LittleFS unavailable; upload the RES/TEXT assets with RUN/uploadfs.sh.");
  startupCrashCheck();
  Serial.println("Commands: C, Enter, Q, R; 0/1 choose current option.");
  renderMenu();
}

void loop() {
  M5.update();
  if (M5.BtnB.wasPressed()) handleCommand('C');
  if (M5.BtnA.wasPressed()) {
    if (stage == Stage::READY) startPlayback();
    else handleCommand('\n');
  }
  while (Serial.available()) handleCommand((char)Serial.read());
  if (stage == Stage::EXIT) {
    M5.Display.fillScreen(TFT_BLACK);
    M5.Display.setCursor(0, 0);
    M5.Display.println("CAT stopped");
    delay(500);
    return;
  }
  if (stage == Stage::RUNNING) {
    const uint32_t now = millis();
    if (now - lastFrame >= FRAME_MS) {
      lastFrame = now;
      drawFrame();
    }
  }
}
