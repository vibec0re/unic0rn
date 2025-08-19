#!/usr/bin/env python3
import socket

def test_tcp_server():
    try:
        # Create socket
        sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        sock.settimeout(5)
        
        # Connect to server
        print("🔌 Connecting to localhost:9090...")
        sock.connect(('localhost', 9090))
        print("✅ Connected!")
        
        # Send test message
        test_msg = "hello world\n"
        print(f"📤 Sending: {test_msg.strip()}")
        sock.send(test_msg.encode())
        
        # Receive response
        response = sock.recv(1024)
        print(f"📥 Received: {response.decode().strip()}")
        
        # Send v1b3c0re test
        test_msg = "vibec0re test message\n"
        print(f"📤 Sending: {test_msg.strip()}")
        sock.send(test_msg.encode())
        
        response = sock.recv(1024)
        print(f"📥 Received: {response.decode().strip()}")
        
        # Close connection
        sock.close()
        print("✅ Test complete!")
        
    except ConnectionRefusedError:
        print("❌ Connection refused - server not listening on port 9090")
    except socket.timeout:
        print("❌ Connection timeout")
    except Exception as e:
        print(f"❌ Error: {e}")

if __name__ == "__main__":
    test_tcp_server()