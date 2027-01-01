#include "calculator.hpp"
#include <charconv>
#include <limits>
#include <system_error>
namespace oreboot::apps {
bool Calculator::parse_display(std::int64_t& value) const noexcept {
 const char* first=display_.data(); const char* last=first+display_.size();
 const auto result=std::from_chars(first,last,value);
 return result.ec==std::errc{} && result.ptr==last;
}
void Calculator::set_error(CalculatorError error) {
 error_=error; display_=error==CalculatorError::division_by_zero ? "DIV/0" : "ERROR";
 pending_operation_=0; replace_display_=true;
}
bool Calculator::digit(char value) {
 if(value<'0'||value>'9') return false;
 if(error_!=CalculatorError::none) clear();
 if(replace_display_) { display_.assign(1,value); replace_display_=false; return true; }
 if(display_=="0") { display_.assign(1,value); return true; }
 if(display_.size()>=19) return false;
 display_.push_back(value); return true;
}
bool Calculator::commit_pending() {
 std::int64_t right=0;
 if(!parse_display(right)) { set_error(CalculatorError::invalid_input); return false; }
 std::int64_t result=0;
 switch(pending_operation_) {
 case '+':
  if((right>0&&accumulator_>std::numeric_limits<std::int64_t>::max()-right)||
     (right<0&&accumulator_<std::numeric_limits<std::int64_t>::min()-right)) {
   set_error(CalculatorError::overflow); return false;
  }
  result=accumulator_+right; break;
 case '-':
  if((right<0&&accumulator_>std::numeric_limits<std::int64_t>::max()+right)||
     (right>0&&accumulator_<std::numeric_limits<std::int64_t>::min()+right)) {
   set_error(CalculatorError::overflow); return false;
  }
  result=accumulator_-right; break;
 case '*':
  if(accumulator_!=0&&right!=0) {
   if((accumulator_==-1&&right==std::numeric_limits<std::int64_t>::min())||
      (right==-1&&accumulator_==std::numeric_limits<std::int64_t>::min())) {
    set_error(CalculatorError::overflow); return false;
   }
   if(accumulator_>0) {
    if(right>0&&accumulator_>std::numeric_limits<std::int64_t>::max()/right) {
     set_error(CalculatorError::overflow); return false;
    }
    if(right<0&&right<std::numeric_limits<std::int64_t>::min()/accumulator_) {
     set_error(CalculatorError::overflow); return false;
    }
   } else {
    if(right>0&&accumulator_<std::numeric_limits<std::int64_t>::min()/right) {
     set_error(CalculatorError::overflow); return false;
    }
    if(right<0&&accumulator_<std::numeric_limits<std::int64_t>::max()/right) {
     set_error(CalculatorError::overflow); return false;
    }
   }
  }
  result=accumulator_*right; break;
 case '/':
  if(right==0) { set_error(CalculatorError::division_by_zero); return false; }
  if(accumulator_==std::numeric_limits<std::int64_t>::min()&&right==-1) {
   set_error(CalculatorError::overflow); return false;
  }
  if(accumulator_%right!=0) { set_error(CalculatorError::invalid_input); return false; }
  result=accumulator_/right; break;
 default: return false;
 }
 accumulator_=result; display_=std::to_string(result); return true;
}
bool Calculator::operation(char value) {
 if(value!='+'&&value!='-'&&value!='*'&&value!='/') return false;
 if(error_!=CalculatorError::none) return false;
 std::int64_t current=0;
 if(!parse_display(current)) { set_error(CalculatorError::invalid_input); return false; }
 if(pending_operation_!=0&&replace_display_) { pending_operation_=value; return true; }
 if(pending_operation_!=0) {
  if(!commit_pending()) return false;
  current=accumulator_;
 }
 accumulator_=current; pending_operation_=value; replace_display_=true; return true;
}
bool Calculator::equals() {
 if(error_!=CalculatorError::none||pending_operation_==0) return false;
 if(!commit_pending()) return false;
 pending_operation_=0; replace_display_=true; return true;
}
void Calculator::clear() {
 display_="0"; accumulator_=0; pending_operation_=0;
 replace_display_=true; error_=CalculatorError::none;
}
void Calculator::backspace() {
 if(error_!=CalculatorError::none||replace_display_) { clear(); return; }
 if(display_.size()<=1) { display_="0"; replace_display_=true; return; }
 display_.pop_back();
}
}
