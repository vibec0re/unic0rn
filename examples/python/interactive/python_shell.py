

import code
import sys

import unic0rn

@unic0rn.app(
    name="Python Shell",
    author="UNIC0RE",
    version="1.0.0",
    description="Interactive Python REPL!",
    contact="anniiiiie"
)
def main():
    print("🐍 Python REPL!")
    print("Python", sys.version)
    print("-" * 40)

    # code.InteractiveConsole(locals=globals()).interact()
    code.interact(local=globals())

if __name__ == "__main__":
    main()
