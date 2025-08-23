#!/usr/bin/env python3
"""
Test WASI filesystem access for Python modules
"""
import sys
import os as os_builtin  # Try to get the builtin if it exists
import unic0rn

@unic0rn.app(
    name="WASI FS Test",
    author="UNIC0RN",
    version="1.0.0",
    description="Test filesystem access in WASI",
)
def main():
    print("🔍 WASI Filesystem Test")
    print(f"Python: {sys.version}")
    print("-" * 50)
    
    # Check sys.path
    print("\n📂 sys.path:")
    for i, path in enumerate(sys.path):
        print(f"  [{i}] {path}")
    
    # Try to list directories
    print("\n📁 Checking directories:")
    for path in sys.path:
        try:
            # Use os_builtin if we have it, otherwise use basic file ops
            if 'os_builtin' in locals() and hasattr(os_builtin, 'listdir'):
                files = os_builtin.listdir(path)
                print(f"  ✅ {path}: {len(files)} items")
                if path == '/runtime/lib/python3.13' and files:
                    # Show first few files
                    print(f"     First 5: {files[:5]}")
            else:
                print(f"  ⚠️  {path}: Can't list (no os.listdir)")
        except Exception as e:
            print(f"  ❌ {path}: {e}")
    
    # Try to manually check for os.py
    print("\n📄 Checking for os.py:")
    os_paths = [
        '/runtime/lib/python3.13/os.py',
        '/runtime/os.py',
        '/storage/os.py'
    ]
    
    for path in os_paths:
        try:
            with open(path, 'r') as f:
                first_line = f.readline()
                print(f"  ✅ {path} exists! First line: {first_line[:50]}")
        except Exception as e:
            print(f"  ❌ {path}: {e}")
    
    # Try direct import with error details
    print("\n🔧 Import attempts:")
    
    # Try importing with __import__ for better error info
    for module in ['os', 'json', 'collections']:
        try:
            print(f"  Trying to import {module}...")
            mod = __import__(module)
            print(f"  ✅ {module} imported: {mod}")
        except ImportError as e:
            print(f"  ❌ ImportError for {module}: {e}")
        except Exception as e:
            print(f"  ❌ Error for {module}: {type(e).__name__}: {e}")
    
    print("\n" + "=" * 50)
    print("Test complete!")

if __name__ == "__main__":
    main()