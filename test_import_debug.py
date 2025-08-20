#!/usr/bin/env python3
"""
Debug Python import system in WASI
"""
import sys
import unic0rn

@unic0rn.app(
    name="Import Debug",
    author="UNIC0RN",
    version="1.0.0",
    description="Debug why imports fail",
)
def main():
    print("🔍 Python Import Debug")
    print(f"Python: {sys.version}")
    print("-" * 50)
    
    # Check if we can even open files
    print("\n📂 Can we read module files?")
    test_file = '/runtime/lib/python3.13/json/__init__.py'
    try:
        with open(test_file, 'r') as f:
            content = f.read(100)
            print(f"✅ Can read {test_file}")
            print(f"   First 100 chars: {content[:100]}")
    except Exception as e:
        print(f"❌ Cannot read {test_file}: {e}")
    
    # Check import machinery
    print("\n🔧 Import machinery:")
    print(f"__import__: {__import__}")
    print(f"sys.meta_path: {sys.meta_path}")
    print(f"sys.path_importer_cache: {list(sys.path_importer_cache.keys())[:3]}...")
    
    # Try import with detailed error
    print("\n📦 Attempting import json with traceback:")
    try:
        import importlib
        import importlib.util
        
        # Try to find the module spec
        spec = importlib.util.find_spec('json')
        print(f"Module spec for 'json': {spec}")
        
        if spec:
            print(f"  Origin: {spec.origin}")
            print(f"  Loader: {spec.loader}")
            
            # Try to load it
            module = importlib.util.module_from_spec(spec)
            print(f"  Created module: {module}")
            
            spec.loader.exec_module(module)
            print(f"  ✅ Module loaded: {module}")
            
            # Add to sys.modules
            sys.modules['json'] = module
            print(f"  Added to sys.modules")
            
            # Test it
            import json
            print(f"  Test: json.dumps([1,2,3]) = {json.dumps([1,2,3])}")
    except Exception as e:
        import traceback
        print(f"❌ Import failed: {e}")
        traceback.print_exc()
    
    # Check if it's a namespace issue
    print("\n🗂️ Namespace test:")
    exec_globals = {}
    exec_locals = {}
    try:
        exec("import json", exec_globals, exec_locals)
        print(f"exec() globals after import: {list(exec_globals.keys())}")
        print(f"exec() locals after import: {list(exec_locals.keys())}")
        
        # Check if json is in there
        if 'json' in exec_locals:
            print(f"✅ json found in locals: {exec_locals['json']}")
        elif 'json' in exec_globals:
            print(f"✅ json found in globals: {exec_globals['json']}")
        else:
            print("❌ json not in namespace after exec import")
    except Exception as e:
        print(f"❌ exec import failed: {e}")
    
    print("\n" + "=" * 50)
    print("Debug complete!")

if __name__ == "__main__":
    main()