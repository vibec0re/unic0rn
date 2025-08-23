#!/usr/bin/env python3
"""
Python REPL for Unic0rn
Interactive Python shell running in WASI!
"""

import sys
import unic0rn

@unic0rn.app(
    name="Python REPL",
    author="UNIC0RN",
    version="1.0.0",
    description="Interactive Python REPL in the browser!",
    contact="repl@unic0rn.dev"
)
def main():
    print("🐍 Python REPL - Interactive Mode!")
    print("Python", sys.version)
    print("Type 'exit()' or Ctrl-D to quit")
    print("-" * 40)
    
    # Try to enable tab completion
    try:
        import readline
        import rlcompleter
        readline.parse_and_bind("tab: complete")
        print("✨ Tab completion enabled!")
    except ImportError:
        print("ℹ️ Tab completion not available (readline missing)")
    
    # Use the actual global namespace - this is the simplest approach that works
    g = globals()
    
    # Simple REPL loop
    while True:
        try:
            # Show prompt
            line = input(">>> ")
            
            if line == "exit()":
                print("Goodbye!")
                break
            
            # Handle special tab case for showing variables
            if line.strip() == '\t' or line.strip().endswith('\t'):
                # Show available variables when just tab is pressed
                # Filter out function names and private vars
                vars_to_show = [k for k in g.keys() if not k.startswith('__') and k not in ['main', 'unic0rn', 'sys', 'builtins']]
                if vars_to_show:
                    print("Available variables:", ', '.join(vars_to_show))
                else:
                    print("No variables defined yet")
                continue
            
            # Execute in the actual global namespace
            try:
                # Try as expression first
                result = eval(line, g)
                if result is not None:
                    print(result)
            except:
                # Try as statement
                try:
                    exec(line, g)
                except Exception as e:
                    print(f"Error: {e}")
                    
        except EOFError:
            print("\nGoodbye!")
            break
        except KeyboardInterrupt:
            print("\nKeyboardInterrupt")
            continue
        except Exception as e:
            print(f"Error: {e}")

if __name__ == "__main__":
    main()