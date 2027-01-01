// C++17 streaming terminal port. Run from repository root.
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
#include <termios.h>
#include <unistd.h>
#include <sys/ioctl.h>
#endif
static bool keyReady(){
#ifdef _WIN32
 return _kbhit()!=0;
#else
 fd_set f; timeval tv{0,0}; FD_ZERO(&f); FD_SET(0,&f); return select(1,&f,0,0,&tv)>0;
#endif
}
static int readKey(){
#ifdef _WIN32
 return _getch();
#else
 termios oldt{},raw{}; tcgetattr(0,&oldt); raw=oldt; raw.c_lflag&=static_cast<tcflag_t>(~(ICANON|ECHO));
 tcsetattr(0,TCSANOW,&raw); int c=std::getchar(); tcsetattr(0,TCSANOW,&oldt); return c;
#endif
}
static void logError(const char*s){std::ofstream f("CRUSH.log",std::ios::app);if(f)f<<"C++ port: "<<s<<'\n';}
static unsigned termSize(bool columns) {
#ifdef _WIN32
 CONSOLE_SCREEN_BUFFER_INFO info{};
 if(GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE),&info))
  return columns ? static_cast<unsigned>(info.srWindow.Right-info.srWindow.Left+1)
                 : static_cast<unsigned>(info.srWindow.Bottom-info.srWindow.Top+1);
#else
 winsize ws{};
 if(ioctl(STDOUT_FILENO,TIOCGWINSZ,&ws)==0) {
  unsigned n=columns?ws.ws_col:ws.ws_row; if(n) return n;
 }
#endif
 return columns?80u:24u;
}
int main(int argc,char**argv){
 const char*path=argc>1?argv[1]:"RES/TEXT/3Df.txt"; std::ifstream in(path); std::string line; bool quit=false;
 if(!in){logError("cannot open animation resource");if(termSize(true)<50)std::cerr<<"CAT ERROR: see CRUSH.log\n";else std::cerr<<"CAT ERROR: cannot open animation resource: "<<path<<'\n';return 2;}
 {std::ifstream m(".cat-running");if(m)logError("previous run ended unexpectedly");}
 {std::ofstream m(".cat-running");m<<"running\n";}
 logError("session started");
 std::cout<<"CAT C++17 | Q: quit\n";
 while(!quit){
  std::cout<<"\x1b[H\x1b[2J";
  unsigned row=0; const unsigned cols=termSize(true), rows=termSize(false);
  while(std::getline(in,line)){
   if(line.rfind("---FRAME---",0)==0)break;
   if(row++ >= (rows>2?rows-2:1))continue;
   std::cout<<line.substr(0,cols)<<'\n';
  }
  std::cout.flush();std::this_thread::sleep_for(std::chrono::milliseconds(100));
  if(keyReady()){int c=readKey();quit=c=='q'||c=='Q'||c==27;}
  if(in.eof()){in.clear();in.seekg(0);}
 }
 std::remove(".cat-running");return 0;
}
