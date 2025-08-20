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
    
    # Keep locals for the session - merge with globals for proper import handling
    import builtins
    local_vars = {'__builtins__': builtins}
    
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
                if local_vars:
                    # Filter out builtins for cleaner display
                    vars_to_show = [k for k in local_vars.keys() if not k.startswith('__')]
                    if vars_to_show:
                        print("Available variables:", ', '.join(vars_to_show))
                    else:
                        print("No variables defined yet")
                else:
                    print("No variables defined yet")
                continue
                
            # Try to evaluate as expression first
            try:
                result = eval(line, local_vars, local_vars)
                if result is not None:
                    print(result)
            except:
                # If eval fails, try exec for statements
                try:
                    exec(line, local_vars, local_vars)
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