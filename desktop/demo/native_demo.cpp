#include "window_manager.hpp"
#include "calculator.hpp"
#include <cassert>
#include <cstdio>
int main() {
 using namespace oreboot::desktop;
 using oreboot::apps::Calculator;
 using oreboot::apps::CalculatorError;
 WindowManager manager;
 const oreboot_rect bounds{32,48,640,400};
 assert(oreboot_ui_abi_version()==1);
 assert(manager.create(1,bounds));
 assert(manager.focused_window().has_value()&&*manager.focused_window()==1);
 assert(manager.create(2,oreboot_rect{80,90,320,240}));
 assert(*manager.focused_window()==2);
 assert(manager.minimize(2)&&!manager.focus(2)&&manager.focus(1));
 const auto first=manager.get(1);
 assert(first.has_value()&&first->state==OREBOOT_WINDOW_NORMAL&&first->focused);
 assert(manager.close(1)&&!manager.focus(1));
 Calculator c;
 assert(c.display()=="0");
 assert(c.digit('1')&&c.digit('2')&&c.operation('+')&&c.digit('3')&&c.equals());
 assert(c.display()=="15");
 assert(c.operation('*')&&c.digit('4')&&c.equals()&&c.display()=="60");
 c.clear();
 assert(c.digit('9')&&c.operation('/')&&c.digit('0')&&!c.equals());
 assert(c.error()==CalculatorError::division_by_zero&&c.display()=="DIV/0");
 c.clear();
 assert(c.digit('1')&&c.digit('0'));
 c.backspace(); assert(c.display()=="1");
 c.clear();
 assert(c.digit('4'));
 for(int i=0;i<9;i++) assert(c.digit('0'));
 assert(c.operation('*'));
 assert(c.digit('4'));
 for(int i=0;i<9;i++) assert(c.digit('0'));
 assert(!c.equals()&&c.error()==CalculatorError::overflow);
 c.clear();
 assert(c.digit('8')&&!c.digit('x')&&c.display()=="8");
 std::puts("PASS: C++ window manager, UI ABI and native calculator core");
 return 0;
}
