import os
import sys
import socket
import argparse
from tqdm import tqdm
import configparser
import threading
import time
import hashlib
import json
import base64

# For network-based transfer as fallback
DEFAULT_PORT = 8765
BUFFER_SIZE = 4096
SERVICE_NAME = "BTFileTransfer"

# Path for the configuration file in the user's home directory
CONFIG_FILE = os.path.join(os.path.expanduser("~"), ".bluetransfer_config")

# --- Configuration Functions ---

def get_friend_address():
    """Reads the friend's address from the config file."""
    config = configparser.ConfigParser()
    if config.read(CONFIG_FILE):
        return config.get('Friend', 'address', fallback=None)
    return None

def set_friend_address(address):
    """Saves the friend's address to the config file."""
    config = configparser.ConfigParser()
    config['Friend'] = {'address': address}
    with open(CONFIG_FILE, 'w') as configfile:
        config.write(configfile)
    print(f"Success! Friend's address set to: {address}")
    print("You can now use '--send <filepath>' to send directly to them.")

def show_friend_address():
    """Prints the currently configured friend's address."""
    address = get_friend_address()
    if address:
        print(f"Your configured friend's address is: {address}")
    else:
        print("You have not configured a friend's address yet.")
        print("Use: python bluetransfer.py --set-friend <ADDRESS>")

def forget_friend_address():
    """Removes the config file to forget the friend's address."""
    if os.path.exists(CONFIG_FILE):
        os.remove(CONFIG_FILE)
        print("Friend's address has been forgotten.")
    else:
        print("No friend was configured to forget.")

# --- Network Discovery Functions ---

def get_local_ip():
    """Get the local IP address of this machine."""
    try:
        # Create a socket to an external address (doesn't actually connect)
        s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        s.connect(("8.8.8.8", 80))
        local_ip = s.getsockname()[0]
        s.close()
        return local_ip
    except:
        return "127.0.0.1"

def broadcast_presence(port):
    """Broadcast presence on the local network for discovery."""
    broadcast_sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    broadcast_sock.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
    
    message = json.dumps({
        "service": SERVICE_NAME,
        "port": port,
        "host": get_local_ip(),
        "hostname": socket.gethostname()
    }).encode('utf-8')
    
    broadcast_address = ('255.255.255.255', 9999)
    
    print(f"Broadcasting presence on the network...")
    while True:
        try:
            broadcast_sock.sendto(message, broadcast_address)
            time.sleep(2)
        except:
            break

def scan_network():
    """Scan the local network for devices running this service."""
    print("Scanning network for file transfer services...")
    print(f"Your IP address: {get_local_ip()}")
    print("Listening for broadcasts for 10 seconds...\n")
    
    listen_sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    listen_sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    listen_sock.bind(('', 9999))
    listen_sock.settimeout(1)
    
    discovered = {}
    start_time = time.time()
    
    while time.time() - start_time < 10:
        try:
            data, addr = listen_sock.recvfrom(1024)
            info = json.loads(data.decode('utf-8'))
            if info['service'] == SERVICE_NAME and info['host'] not in discovered:
                discovered[info['host']] = info
                print(f"  - Found: {info['hostname']} at {info['host']}:{info['port']}")
        except socket.timeout:
            continue
        except:
            continue
    
    listen_sock.close()
    
    if not discovered:
        print("\nNo devices found. Make sure:")
        print("  1. The receiving device is running with --receive")
        print("  2. Both devices are on the same network")
        print("  3. Firewall is not blocking the connection")
    else:
        print(f"\nFound {len(discovered)} device(s)")
    
    return discovered

# --- File Transfer Functions ---

def run_server(port=DEFAULT_PORT):
    """Run the server to receive files."""
    server_sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    server_sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    
    # Try to bind to the specified port, or find an available one
    bound = False
    original_port = port
    for attempt in range(10):
        try:
            server_sock.bind(('', port))
            bound = True
            break
        except OSError:
            port = original_port + attempt + 1
    
    if not bound:
        print(f"Error: Could not bind to any port from {original_port} to {port}")
        return
    
    server_sock.listen(1)
    
    # Start broadcasting presence in a separate thread
    broadcast_thread = threading.Thread(target=broadcast_presence, args=(port,), daemon=True)
    broadcast_thread.start()
    
    print(f"Waiting for connections on {get_local_ip()}:{port}")
    print(f"Tell the sender to use: python {sys.argv[0]} --send {get_local_ip()} <filename>")
    print("Or they can use --scan to discover this device automatically")
    print("\nPress Ctrl+C to stop...\n")
    
    try:
        while True:
            client_sock, client_addr = server_sock.accept()
            print(f"Connection from {client_addr[0]}:{client_addr[1]}")
            
            try:
                # Receive metadata
                metadata_length = int.from_bytes(client_sock.recv(4), 'big')
                metadata = json.loads(client_sock.recv(metadata_length).decode('utf-8'))
                
                filename = os.path.basename(metadata['filename'])
                filesize = metadata['filesize']
                file_hash = metadata.get('hash', '')
                
                # Ensure filename is safe and unique
                base_name, extension = os.path.splitext(filename)
                counter = 1
                while os.path.exists(filename):
                    filename = f"{base_name}_{counter}{extension}"
                    counter += 1
                
                print(f"Receiving: {filename} ({filesize:,} bytes)")
                
                # Send acknowledgment
                client_sock.send(b"OK")
                
                # Receive file
                hasher = hashlib.sha256()
                with open(filename, 'wb') as f:
                    with tqdm(total=filesize, unit='B', unit_scale=True, desc=filename) as pbar:
                        bytes_received = 0
                        while bytes_received < filesize:
                            chunk = client_sock.recv(min(BUFFER_SIZE, filesize - bytes_received))
                            if not chunk:
                                break
                            f.write(chunk)
                            hasher.update(chunk)
                            bytes_received += len(chunk)
                            pbar.update(len(chunk))
                
                # Verify hash if provided
                if file_hash:
                    calculated_hash = hasher.hexdigest()
                    if calculated_hash == file_hash:
                        print(f"✓ File integrity verified")
                    else:
                        print(f"⚠ Warning: File hash mismatch!")
                
                print(f"✓ Successfully received: {filename}\n")
                
            except Exception as e:
                print(f"Error receiving file: {e}")
            finally:
                client_sock.close()
                
    except KeyboardInterrupt:
        print("\n\nServer stopped.")
    except Exception as e:
        print(f"Server error: {e}")
    finally:
        server_sock.close()

def send_file(filepath, target=None, port=DEFAULT_PORT):
    """Send a file to a target device."""
    if not os.path.exists(filepath):
        print(f"Error: File not found: {filepath}")
        return
    
    # Determine target
    if not target:
        friend = get_friend_address()
        if friend:
            target = friend
            print(f"Using friend's address: {target}")
        else:
            # Try to discover devices
            devices = scan_network()
            if len(devices) == 1:
                target = list(devices.keys())[0]
                port = devices[target]['port']
                print(f"\nConnecting to {devices[target]['hostname']} at {target}:{port}")
            elif len(devices) > 1:
                print("\nMultiple devices found. Please specify which one:")
                for host, info in devices.items():
                    print(f"  python {sys.argv[0]} --send {host} {filepath}")
                return
            else:
                print("\nNo devices found. Please specify an IP address or hostname.")
                return
    
    # Parse target if it contains port
    if ':' in target:
        target, port = target.split(':')
        port = int(port)
    
    print(f"Connecting to {target}:{port}...")
    
    try:
        # Connect to server
        sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        sock.settimeout(10)
        sock.connect((target, port))
        print("Connected!")
        
        # Prepare metadata
        filesize = os.path.getsize(filepath)
        filename = os.path.basename(filepath)
        
        # Calculate file hash for integrity check
        hasher = hashlib.sha256()
        with open(filepath, 'rb') as f:
            while True:
                chunk = f.read(8192)
                if not chunk:
                    break
                hasher.update(chunk)
        file_hash = hasher.hexdigest()
        
        metadata = json.dumps({
            'filename': filename,
            'filesize': filesize,
            'hash': file_hash
        }).encode('utf-8')
        
        # Send metadata
        sock.send(len(metadata).to_bytes(4, 'big'))
        sock.send(metadata)
        
        # Wait for acknowledgment
        ack = sock.recv(2)
        if ack != b"OK":
            print("Error: Server did not acknowledge")
            return
        
        # Send file
        print(f"Sending: {filename} ({filesize:,} bytes)")
        with open(filepath, 'rb') as f:
            with tqdm(total=filesize, unit='B', unit_scale=True, desc=filename) as pbar:
                bytes_sent = 0
                while bytes_sent < filesize:
                    chunk = f.read(BUFFER_SIZE)
                    if not chunk:
                        break
                    sock.send(chunk)
                    bytes_sent += len(chunk)
                    pbar.update(len(chunk))
        
        print(f"✓ File sent successfully!")
        
    except socket.timeout:
        print("Error: Connection timeout. Make sure the receiver is running.")
    except ConnectionRefusedError:
        print(f"Error: Connection refused. Make sure the receiver is running on {target}:{port}")
    except Exception as e:
        print(f"Error: {e}")
    finally:
        sock.close()

def show_ip():
    """Display the local IP address and hostname."""
    ip = get_local_ip()
    hostname = socket.gethostname()
    print(f"Your device information:")
    print(f"  Hostname: {hostname}")
    print(f"  IP Address: {ip}")
    print(f"\nOthers can send files to you using:")
    print(f"  python {sys.argv[0]} --send {ip} <filename>")

def main():
    """Main function."""
    parser = argparse.ArgumentParser(
        description="File Transfer Tool - Send files over local network",
        epilog="Examples:\n"
               "  Receive files:     python %(prog)s --receive\n"
               "  Send a file:       python %(prog)s --send 192.168.1.100 document.pdf\n"
               "  Scan network:      python %(prog)s --scan\n"
               "  Set friend:        python %(prog)s --set-friend 192.168.1.100\n"
               "  Send to friend:    python %(prog)s --send document.pdf",
        formatter_class=argparse.RawTextHelpFormatter
    )
    
    # Actions
    action = parser.add_mutually_exclusive_group()
    action.add_argument('--receive', '-r', action='store_true', 
                       help='Receive files (starts server)')
    action.add_argument('--send', '-s', nargs='+', metavar='[TARGET] FILE',
                       help='Send a file to TARGET (IP or hostname)')
    action.add_argument('--scan', action='store_true',
                       help='Scan network for available devices')
    action.add_argument('--ip', action='store_true',
                       help='Show your IP address')
    
    # Configuration
    config = parser.add_argument_group('Friend Configuration')
    config.add_argument('--set-friend', metavar='ADDRESS',
                       help='Set default target address')
    config.add_argument('--who-is-friend', action='store_true',
                       help='Show configured friend')
    config.add_argument('--forget-friend', action='store_true',
                       help='Remove configured friend')
    
    # Options
    parser.add_argument('--port', '-p', type=int, default=DEFAULT_PORT,
                       help=f'Port to use (default: {DEFAULT_PORT})')
    
    args = parser.parse_args()
    
    # Handle configuration commands
    if args.set_friend:
        set_friend_address(args.set_friend)
    elif args.who_is_friend:
        show_friend_address()
    elif args.forget_friend:
        forget_friend_address()
    # Handle main actions
    elif args.receive:
        run_server(args.port)
    elif args.send:
        if len(args.send) == 1:
            # Just filepath, use friend or discover
            send_file(args.send[0], port=args.port)
        elif len(args.send) == 2:
            # Target and filepath
            send_file(args.send[1], args.send[0], port=args.port)
        else:
            parser.error("Invalid arguments for --send")
    elif args.scan:
        scan_network()
    elif args.ip:
        show_ip()
    else:
        parser.print_help()

if __name__ == "__main__":
    main()