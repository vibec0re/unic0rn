#!/usr/bin/env python3
"""
Debug why json import doesn't work
"""
import sys
import unic0rn

@unic0rn.app(
    name="JSON Import Debug",
    author="UNIC0RN",
    version="1.0.0",
    description="Debug json import issue",
)
def main():
    print("🔍 JSON Import Debug")
    print("-" * 50)
    
    # First check sys.modules before import
    print("sys.modules before import:")
    print(f"  'json' in sys.modules: {'json' in sys.modules}")
    
    # Try import with detailed checking
    print("\nAttempting: import json")
    import json
    
    print(f"After import:")
    print(f"  json object: {json}")
    print(f"  json type: {type(json)}")
    print(f"  'json' in sys.modules: {'json' in sys.modules}")
    
    if 'json' in sys.modules:
        mod = sys.modules['json']
        print(f"  sys.modules['json']: {mod}")
        print(f"  Module __name__: {getattr(mod, '__name__', 'NO __name__')}")
        print(f"  Module __file__: {getattr(mod, '__file__', 'NO __file__')}")
        print(f"  Module __package__: {getattr(mod, '__package__', 'NO __package__')}")
        print(f"  Module __dict__ keys: {list(mod.__dict__.keys())[:10]}...")
        
        # Check for key functions
        print(f"\n  Has 'dumps'?: {'dumps' in dir(mod)}")
        print(f"  Has 'loads'?: {'loads' in dir(mod)}")
        print(f"  Has 'JSONEncoder'?: {'JSONEncoder' in dir(mod)}")
        print(f"  Has 'JSONDecoder'?: {'JSONDecoder' in dir(mod)}")
        
        # Check what IS in the module
        attrs = [a for a in dir(mod) if not a.startswith('_')]
        print(f"  Non-private attributes: {attrs}")
        
        # Try to access dumps directly
        print(f"\n  Trying to access json.dumps:")
        try:
            dumps_func = getattr(mod, 'dumps', None)
            print(f"    getattr(mod, 'dumps'): {dumps_func}")
            if dumps_func:
                result = dumps_func([1, 2, 3])
                print(f"    ✅ dumps([1,2,3]) = {result}")
        except Exception as e:
            print(f"    ❌ Error: {e}")
    
    # Also check the json variable directly
    print(f"\nDirect json variable check:")
    print(f"  dir(json): {dir(json)[:10]}...")
    print(f"  json.__dict__ keys: {list(json.__dict__.keys())[:10] if hasattr(json, '__dict__') else 'NO __dict__'}...")
    
    # Try to manually import the submodules
    print(f"\nManual submodule import test:")
    try:
        import json.decoder
        print(f"  ✅ json.decoder imported: {json.decoder}")
    except Exception as e:
        print(f"  ❌ json.decoder failed: {e}")
        
    try:
        import json.encoder
        print(f"  ✅ json.encoder imported: {json.encoder}")
    except Exception as e:
        print(f"  ❌ json.encoder failed: {e}")
    
    print("\n" + "=" * 50)

if __name__ == "__main__":
    main()