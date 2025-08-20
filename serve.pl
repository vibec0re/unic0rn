#!/usr/bin/perl
use strict;
use warnings;
use Socket;
use IO::Handle;

my $port = 8080;
my $dir = 'unic0rn_web/dist';
chdir($dir) or die "Cannot change to directory $dir: $!";

socket(SERVER, PF_INET, SOCK_STREAM, getprotobyname('tcp')) or die "socket: $!";
setsockopt(SERVER, SOL_SOCKET, SO_REUSEADDR, 1) or die "setsockopt: $!";
bind(SERVER, sockaddr_in($port, INADDR_ANY)) or die "bind: $!";
listen(SERVER, SOMAXCONN) or die "listen: $!";

print "Serving HTTP on port $port from $dir...\n";

while (accept(CLIENT, SERVER)) {
    CLIENT->autoflush(1);
    
    my $request = <CLIENT>;
    if ($request =~ m|GET /(\S*) |) {
        my $file = $1 || 'index.html';
        $file = 'index.html' if $file eq '';
        
        if (-f $file && $file !~ /\.\./) {
            open(my $fh, '<', $file) or next;
            binmode($fh);
            my $content = do { local $/; <$fh> };
            close($fh);
            
            my $type = 'text/html';
            $type = 'application/javascript' if $file =~ /\.js$/;
            $type = 'text/css' if $file =~ /\.css$/;
            $type = 'application/wasm' if $file =~ /\.wasm$/;
            
            print CLIENT "HTTP/1.0 200 OK\r\n";
            print CLIENT "Content-Type: $type\r\n";
            print CLIENT "Content-Length: " . length($content) . "\r\n";
            print CLIENT "Access-Control-Allow-Origin: *\r\n";
            print CLIENT "\r\n";
            print CLIENT $content;
        } else {
            print CLIENT "HTTP/1.0 404 Not Found\r\n\r\n";
        }
    }
    close(CLIENT);
}