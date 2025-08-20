#!/usr/bin/env python
"""
A simple test Python application for Unic0rn!
"""

import unic0rn

@unic0rn.app(
    name="Python Hello",
    author="VibecOre",
    version="1.0.0",
    description="First Python app on Unic0rn!",
    contact="test@example.com"
)
def main():
    print("🐍 Hello from Python on WASI!")
    print("This is running inside the Unic0rn platform!")
    
    # Test some Python features
    print("\n📊 Testing Python features:")
    
    # Lists and loops
    items = ["Apple", "Banana", "Cherry"]
    for i, item in enumerate(items, 1):
        print(f"  {i}. {item}")
    
    # Dictionary
    data = {"platform": "Unic0rn", "runtime": "WASI", "language": "Python"}
    print("\n📦 System info:")
    for key, value in data.items():
        print(f"  {key}: {value}")
    
    # Some computation
    print("\n🔢 Computing fibonacci(10):", fibonacci(10))
    
    print("\n✅ Python app completed successfully!")

def fibonacci(n):
    if n <= 1:
        return n
    return fibonacci(n-1) + fibonacci(n-2)

if __name__ == "__main__":
    main()