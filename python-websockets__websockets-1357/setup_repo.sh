#!/bin/bash
set -e
if [ -d "/testbed" ]; then
    rm -rf /testbed
fi
# 创建 testbed 目录
mkdir -p /testbed

echo ">>> Cloning repository: python-websockets/websockets..."
# Clone 代码到 /testbed/repo_name
git clone https://github.com/python-websockets/websockets.git /testbed/websockets

echo ">>> Checking out commit: 89fc4086b9bd8bb4c070284276c2eb5973f8b27c..."
cd /testbed/websockets
git checkout 89fc4086b9bd8bb4c070284276c2eb5973f8b27c

echo ">>> Repository setup complete."
