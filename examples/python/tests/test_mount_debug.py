#!/usr/bin/env python3
"""
Debug WASI file mounting and import behavior
"""
import sys
import unic0rn

@unic0rn.app(
    name="Mount Debug",
    author="UNIC0RN",
    version="1.0.0",
    description="Debug file mounting and imports",
)
def main():
    print("🔍 WASI Mount & Import Debug")
    print(f"Python: {sys.version}")
    print("-" * 50)
    
    # Test 1: Can we actually read files?
    print("\n📁 Testing file access:")
    test_paths = [
        '/runtime/lib/python3.13/json/__init__.py',
        '/runtime/lib/python3.13/os.py',
        '/runtime/lib/python3.13/sys.py',  # This won't exist, sys is builtin
    ]
    
    for path in test_paths:
        try:
            with open(path, 'r') as f:
                size = len(f.read())
                print(f"  ✅ {path}: {size} bytes")
        except FileNotFoundError:
            print(f"  ❌ {path}: File not found")
        except Exception as e:
            print(f"  ❌ {path}: {e}")
    
    # Test 2: Import behavior
    print("\n🐍 Import behavior tests:")
    
    # Test nonsense import (should fail)
    print("1. import ojanfds (nonsense - should fail):")
    try:
        import ojanfds
        print("  ⚠️ WEIRD: Import succeeded?!")
    except ImportError as e:
        print(f"  ✅ Expected ImportError: {e}")
    
    # Test json import (doesn't error but doesn't work)
    print("\n2. import json (real module):")
    try:
        import json as json_module
        print(f"  ✅ Import succeeded: {json_module}")
        print(f"  Module __file__: {getattr(json_module, '__file__', 'NO __file__')}")
        print(f"  Module __name__: {getattr(json_module, '__name__', 'NO __name__')}")
        
        # Try to use it
        try:
            result = json_module.dumps([1, 2, 3])
            print(f"  ✅ json.dumps works: {result}")
        except Exception as e:
            print(f"  ❌ json.dumps failed: {e}")
            
        # Check what's in the module
        print(f"  Module attributes: {dir(json_module)[:5]}...")
    except ImportError as e:
        print(f"  ❌ ImportError: {e}")
    except Exception as e:
        print(f"  ❌ Unexpected error: {type(e).__name__}: {e}")
    
    # Test 3: Check sys.modules after import
    print("\n📦 sys.modules check:")
    if 'json' in sys.modules:
        print(f"  ✅ 'json' is in sys.modules: {sys.modules['json']}")
    else:
        print("  ❌ 'json' NOT in sys.modules after import")
    
    # Test 4: Manual import with __import__
    print("\n🔧 Manual __import__('json'):")
    try:
        json_manual = __import__('json')
        print(f"  ✅ __import__ returned: {json_manual}")
        
        # Check if it's a real module or something weird
        print(f"  Type: {type(json_manual)}")
        print(f"  Has dumps?: {'dumps' in dir(json_manual)}")
        
        if hasattr(json_manual, 'dumps'):
            try:
                result = json_manual.dumps({"test": 123})
                print(f"  ✅ dumps works: {result}")
            except Exception as e:
                print(f"  ❌ dumps failed: {e}")
    except Exception as e:
        import traceback
        print(f"  ❌ Failed: {e}")
        traceback.print_exc()
    
    # Test 5: Check if it's a path issue
    print("\n🛤️ sys.path check:")
    for i, p in enumerate(sys.path):
        print(f"  [{i}] {p}")
        
    # Test 6: Try to exec import in namespace
    print("\n📝 exec('import json') test:")
    namespace = {'__builtins__': __builtins__}
    try:
        exec("import json", namespace)
        if 'json' in namespace:
            print(f"  ✅ json in namespace: {namespace['json']}")
            print(f"  Type: {type(namespace['json'])}")
            if hasattr(namespace['json'], 'dumps'):
                print(f"  ✅ Has dumps method")
            else:
                print(f"  ❌ NO dumps method!")
        else:
            print("  ❌ json NOT in namespace after exec")
    except Exception as e:
        print(f"  ❌ exec failed: {e}")
    
    print("\n" + "=" * 50)
    print("Debug complete!")

if __name__ == "__main__":
    main()