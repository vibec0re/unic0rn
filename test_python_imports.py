#!/usr/bin/env python3
"""
Test Python imports in Unic0rn WASI environment
"""
import sys
import unic0rn

@unic0rn.app(
    name="Python Import Test",
    author="UNIC0RN",
    version="1.0.0",
    description="Test Python stdlib imports",
)
def main():
    print("🐍 Python Import Test")
    print(f"Python version: {sys.version}")
    print(f"sys.path: {sys.path}")
    print("-" * 40)
    
    # Test pure Python imports
    test_imports = [
        ("os", "Pure Python module"),
        ("json", "Pure Python JSON"),
        ("datetime", "Date/time handling"),
        ("collections", "Collections module"),
        ("re", "Regular expressions"),
        ("math", "Math module (C extension)"),
        ("hashlib", "Hash functions (C extension)"),
        ("sqlite3", "SQLite (C extension)"),
    ]
    
    for module_name, description in test_imports:
        try:
            module = __import__(module_name)
            print(f"✅ {module_name:12} - {description}")
            # Try to use the module
            if module_name == "math":
                print(f"   math.pi = {module.pi}")
            elif module_name == "json":
                print(f"   json.dumps([1,2,3]) = {module.dumps([1,2,3])}")
        except ImportError as e:
            print(f"❌ {module_name:12} - FAILED: {e}")
        except Exception as e:
            print(f"⚠️  {module_name:12} - ERROR: {e}")
    
    print("-" * 40)
    print("Test complete!")

if __name__ == "__main__":
    main()