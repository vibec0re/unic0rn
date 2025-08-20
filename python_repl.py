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
    
    # Simple REPL loop
    while True:
        try:
            # Show prompt
            line = input(">>> ")
            
            if line == "exit()":
                print("Goodbye!")
                break
                
            # Try to evaluate as expression first
            try:
                result = eval(line)
                if result is not None:
                    print(result)
            except:
                # If eval fails, try exec for statements
                try:
                    exec(line)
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