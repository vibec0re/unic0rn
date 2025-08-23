#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Simple UTF-8 test
"""
import sys
import unic0rn

@unic0rn.app(
    name="UTF-8 Simple",
    author="UNIC0RN",
    version="1.0.0",
    description="Simple UTF-8 test",
)
def main():
    # First test ASCII
    print("ASCII: Hello World")
    
    # Then test UTF-8
    print("UTF-8: 🦄 emoji test")
    print("Chinese: 你好")
    print("Box: ╔═╗")
    
    # Test if it's a stdout encoding issue
    sys.stdout.flush()
    
    # Try to force UTF-8
    import locale
    print(f"Locale: {locale.getpreferredencoding()}")
    print(f"stdout encoding: {sys.stdout.encoding}")
    
    # Try raw bytes
    sys.stdout.buffer.write("Raw UTF-8: 🚀\n".encode('utf-8'))
    sys.stdout.buffer.flush()

if __name__ == "__main__":
    main()