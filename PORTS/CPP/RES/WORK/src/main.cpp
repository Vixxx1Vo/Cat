// Cat C++17 port: both full animation resources are external text files in RES/TEXT.
#include <chrono>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <string>
#include <thread>
#ifdef _WIN32
#include <conio.h>
#include <windows.h>
#else
#include <sys/select.h>
#include <sys/ioctl.h>
#include <termios.h>
#include <unistd.h>
static termios savedTermios{};
static bool rawEnabled=false;
static void terminalRaw(bool enable){
 if(enable&&!rawEnabled&&tcgetattr(STDIN_FILENO,&savedTermios)==0){
  termios raw=savedTermios; raw.c_lflag&=static_cast<tcflag_t>(~(ICANON|ECHO));
  raw.c_cc[VMIN]=0;raw.c_cc[VTIME]=0;tcsetattr(STDIN_FILENO,TCSANOW,&raw);rawEnabled=true;
 }else if(!enable&&rawEnabled){tcsetattr(STDIN_FILENO,TCSANOW,&savedTermios);rawEnabled=false;}
}
#endif
static bool keyReady(){
#ifdef _WIN32
 return _kbhit()!=0;
#else
 fd_set f;timeval tv{0,0};FD_ZERO(&f);FD_SET(STDIN_FILENO,&f);return select(STDIN_FILENO+1,&f,nullptr,nullptr,&tv)>0;
#endif
}
static int readKey(){
#ifdef _WIN32
 return _getch();
#else
 unsigned char c;return read(STDIN_FILENO,&c,1)==1?c:-1;
#endif
}
static unsigned termSize(bool columns){
#ifdef _WIN32
 CONSOLE_SCREEN_BUFFER_INFO i;
 if(GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE),&i))
  return columns?static_cast<unsigned>(i.srWindow.Right-i.srWindow.Left+1):static_cast<unsigned>(i.srWindow.Bottom-i.srWindow.Top+1);
#else
 winsize w{};if(ioctl(STDOUT_FILENO,TIOCGWINSZ,&w)==0){unsigned n=columns?w.ws_col:w.ws_row;if(n)return n;}
#endif
 return columns?80u:24u;
}
static const char* chooseResource(){
 for(;;){std::cout<<"CAT / select animation\\n0 - Main\\n1 - Mini\\nQ - Quit\\n"<<std::flush;
  char c=0;std::cin.get(c);if(c=='0')return "RES/TEXT/3Df.txt";if(c=='1')return "RES/TEXT/3Df2.txt";if(c=='q'||c=='Q')return nullptr;}
}
static bool drawFrame(std::ifstream& in){
 std::string line;unsigned row=0;const unsigned cols=termSize(true),rows=termSize(false);bool got=false;
 std::cout<<"\\x1b[H\\x1b[2J";
 while(std::getline(in,line)){
  if(line=="---FRAME---")return true;got=true;
  if(row++ >= (rows>2?rows-2:1))continue;
  if(line.size()>cols)line.resize(cols);
  std::cout<<line<<'\\n';
 }
 return got;
}
int main(){
 const char*path=chooseResource();if(!path)return 0;
 std::ifstream in(path);if(!in){std::cerr<<"CAT ERROR: cannot open "<<path<<'\\n';return 2;}
#ifndef _WIN32
 terminalRaw(true);
#endif
 bool quit=false;
 while(!quit){
  if(!drawFrame(in)){in.clear();in.seekg(0);continue;}
  std::cout.flush();std::this_thread::sleep_for(std::chrono::milliseconds(100));
  if(keyReady()){int c=readKey();quit=c=='q'||c=='Q'||c==27;}
 }
#ifndef _WIN32
 terminalRaw(false);
#endif
 std::cout<<"\\x1b[H\\x1b[2JCAT stopped\\n";return 0;
}
