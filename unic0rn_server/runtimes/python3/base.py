#!/usr/bin/env python3
"""
Base wrapper for Unic0rn Python apps - SIMPLIFIED VERSION
"""
import os
import sys

def main():
    stage = os.environ.get('UCRN_STAGE', 'main')
    script_name = sys.argv[1] if len(sys.argv) > 1 else 'app.py'
    
    if stage == 'main':
        # Just run the script
        script_path = f'/storage/{script_name}'
        try:
            print(f"🐍 Running: {script_name}", flush=True)
            with open(script_path, 'r') as f:
                exec(f.read(), {'__name__': '__main__'})
            print(f"✅ Completed!", flush=True)
        except Exception as e:
            print(f"❌ Error: {e}", file=sys.stderr, flush=True)
            import traceback
            traceback.print_exc()
    
    elif stage == 'manifest':
        # Try to extract manifest from decorator
        script_path = f'/storage/{script_name}'
        manifest = None
        
        try:
            # Import unic0rn module
            sys.path.insert(0, '/runtime')
            import unic0rn
            
            # Read and exec the script to trigger decorator
            with open(script_path, 'r') as f:
                code = f.read()
                # Create namespace with unic0rn module  
                # Use '__manifest__' to avoid running main()
                namespace = {'unic0rn': unic0rn, '__name__': '__manifest__'}
                exec(code, namespace)
            
            # Get manifest from unic0rn module
            manifest = unic0rn._manifest
        except Exception:
            pass
        
        # Only output manifest if decorator was found
        if manifest:
            print("APPv1")
            print(f"NAME: {manifest.get('name', 'Python Script')}")
            print(f"AUTHOR: {manifest.get('author', 'User')}")
            print(f"CONTACT: {manifest.get('contact', '')}")
            print(f"VERSION: {manifest.get('version', '1.0.0')}")
            print(f"DESCRIPTION: {manifest.get('description', 'Python script on WASI')}")
        else:
            # No decorator found - output error
            print("ERROR: Python script must use @unic0rn.app decorator")
            print("Example:")
            print("  import unic0rn")
            print("  @unic0rn.app(name='MyApp', author='Me', version='1.0.0', description='My app')")
            print("  def main():")
            print("      print('Hello!')")

if __name__ == '__main__':
    main()