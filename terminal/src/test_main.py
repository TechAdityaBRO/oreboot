import unittest
from unittest.mock import patch

from main import execute


class TerminalCommandTests(unittest.TestCase):
    def test_echo(self):
        with patch("builtins.print") as output:
            self.assertTrue(execute("echo hello oreboot"))
        output.assert_called_once_with("hello oreboot")

    def test_unknown_command_is_handled(self):
        with patch("builtins.print") as output:
            self.assertTrue(execute("not-a-command"))
        self.assertGreaterEqual(output.call_count, 1)

    def test_exit_requests_shutdown(self):
        self.assertFalse(execute("exit"))

    def test_empty_line_keeps_running(self):
        self.assertTrue(execute("   "))


if __name__ == "__main__":
    unittest.main()
