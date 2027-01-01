#ifndef OREBOOT_CALCULATOR_HPP
#define OREBOOT_CALCULATOR_HPP
#include <cstdint>
#include <string>
namespace oreboot::apps {
enum class CalculatorError { none, invalid_input, overflow, division_by_zero };
class Calculator {
public:
 bool digit(char value);
 bool operation(char value);
 bool equals();
 void clear();
 void backspace();
 const std::string& display() const noexcept { return display_; }
 CalculatorError error() const noexcept { return error_; }
private:
 bool parse_display(std::int64_t& value) const noexcept;
 bool commit_pending();
 void set_error(CalculatorError error);
 std::string display_{"0"};
 std::int64_t accumulator_{0};
 char pending_operation_{0};
 bool replace_display_{true};
 CalculatorError error_{CalculatorError::none};
};
}
#endif
