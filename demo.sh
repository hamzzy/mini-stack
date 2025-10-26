#!/bin/bash

# Mini OrbStack Demo Script

echo "🦀 Mini OrbStack Demo"
echo "===================="
echo ""

echo "1. Starting the daemon..."
cargo run --bin orbstackd &
DAEMON_PID=$!
sleep 3

echo "2. Testing API endpoints..."
echo "   System info:"
curl -s http://127.0.0.1:8080/info | jq .
echo ""

echo "   Version:"
curl -s http://127.0.0.1:8080/version | jq .
echo ""

echo "   Containers:"
curl -s http://127.0.0.1:8080/containers | jq .
echo ""

echo "3. Testing CLI..."
echo "   CLI help:"
cargo run --bin orbstack -- --help
echo ""

echo "   System info via CLI:"
cargo run --bin orbstack -- info | jq .
echo ""

echo "   Container list via CLI:"
cargo run --bin orbstack -- container list | jq .
echo ""

echo "4. Starting guest agent..."
cargo run --bin guest-agent &
GUEST_PID=$!
sleep 2

echo "   Guest agent health:"
curl -s http://127.0.0.1:8081/health | jq .
echo ""

echo "5. Cleanup..."
kill $DAEMON_PID $GUEST_PID 2>/dev/null
echo "   Processes stopped."
echo ""

echo "✅ Demo complete! Mini OrbStack is working."
echo ""
echo "Next steps:"
echo "- Implement OCI image pulling"
echo "- Add Swift VM integration"
echo "- Implement container lifecycle management"
echo "- Add volume mounting"
echo "- Implement networking"
