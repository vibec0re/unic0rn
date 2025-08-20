import sys
print("Python version:", sys.version)
print("Testing tab behavior...")

# Try to enable readline if available
try:
    import readline
    print("readline is available!")
    import rlcompleter
    readline.parse_and_bind("tab: complete")
    print("Tab completion enabled")
except ImportError:
    print("readline not available")

# Simple REPL
while True:
    try:
        line = input(">>> ")
        if line == "exit()":
            break
        print(f"Got: {repr(line)}")
    except EOFError:
        break
