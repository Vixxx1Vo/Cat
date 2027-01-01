// C++17 streaming terminal port. Run from repository root.
#include <chrono>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <thread>
#ifdef _WIN32
#include <conio.h>
#else
#include <sys/select.h>
#include <termios.h>
#include <unistd.h>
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
int main(int argc,char**argv){
 const char*path=argc>1?argv[1]:"RES/TEXT/3Df.txt"; std::ifstream in(path); std::string line; bool quit=false;
 if(!in){logError("cannot open animation resource");std::cerr<<"CAT: resource error\n";return 2;}
 {std::ifstream m(".cat-running");if(m)logError("previous run ended unexpectedly");}
 {std::ofstream m(".cat-running");m<<"running\n";}
 logError("session started");
 std::cout<<"CAT C++17 | Q: quit\n";
 while(!quit){
  std::cout<<"\x1b[H\x1b[2J";
  while(std::getline(in,line)){if(line.rfind("---FRAME---",0)==0)break;std::cout<<line<<'\n';}
  std::cout.flush();std::this_thread::sleep_for(std::chrono::milliseconds(100));
  if(keyReady()){int c=readKey();quit=c=='q'||c=='Q'||c==27;}
  if(in.eof()){in.clear();in.seekg(0);}
 }
 std::remove(".cat-running");return 0;
}
