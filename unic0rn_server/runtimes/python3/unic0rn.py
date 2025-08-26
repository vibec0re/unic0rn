"""
Unic0rn Python SDK - Decorator for WASI Python apps
"""
import functools
import json
import os
import sys

_manifest = None

def app(name, author="Unknown", version="1.0.0", description="", contact="", auto_restart=False, restart_policy="Never"):
    """
    Decorator to mark the main function and provide app metadata.
    
    Example:
        @unic0rn.app(
            name="My App",
            author="developer",
            version="1.0.0",
            description="A cool Python app",
            auto_restart=True
        )
        def main():
            print("Hello from Python!")
    """
    def decorator(func):
        global _manifest
        _manifest = {
            "name": name,
            "author": author,
            "version": version,
            "description": description,
            "contact": contact,
            "options": {
                "auto_restart": auto_restart,
                "restart_policy": restart_policy
            }
        }
        
        @functools.wraps(func)
        def wrapper(*args, **kwargs):
            return func(*args, **kwargs)
        return wrapper
    return decorator

def get_manifest():
    """Get the captured manifest from decorator"""
    return _manifest

# Helper functions for Unic0rn platform
def success(msg):
    """Format success message"""
    return f"✅ {msg}"

def error(msg):
    """Format error message"""
    return f"❌ {msg}"

def info(msg):
    """Format info message"""
    return f"ℹ️ {msg}"

def vibec0re(text):
    """Transform text to v1b3c0re style!"""
    transforms = {
        'e': '3', 'E': '3',
        'i': '1', 'I': '1', 
        'o': '0', 'O': '0',
        'a': '4', 'A': '4',
        's': '5', 'S': '5',
        't': '7', 'T': '7',
        'g': '9', 'G': '9',
        'b': '8', 'B': '8'
    }
    result = ""
    for c in text:
        result += transforms.get(c, c)
    return f"💫 {result} <3 <3 <3"