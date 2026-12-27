import unittest
from utils import get_config_status

class TestConfig(unittest.TestCase):
    def test_no_config(self):
        self.assertEqual(get_config_status(None), "No config")

    def test_config_found(self):
        self.assertEqual(get_config_status({"key": "value"}), "Config found")

if __name__ == "__main__":
    unittest.main()
