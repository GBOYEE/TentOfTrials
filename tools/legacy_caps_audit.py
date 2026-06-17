#!/usr/bin/env python3
"""
Legacy Caps Audit Tool
======================
Verifies that every file containing 'legacy' (case-insensitive) also contains 'LEGACY' in all caps.
Reports violations and can auto-fix by adding a LEGACY comment.
"""

import os
import subprocess
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).parent

# File extensions to scan
EXTENSIONS = {'.py', '.ts', '.tsx', '.js', '.rs', '.c', '.h', '.go', '.md', '.sh', '.yaml', '.yml', '.toml', '.json'}

# Directories to skip
SKIP_DIRS = {'.git', 'node_modules', 'diagnostic', 'screenshots', '__pycache__', '.venv', 'venv'}

# Comment style by extension
COMMENT_STYLES = {
    '.py': '# LEGACY',
    '.sh': '# LEGACY',
    '.yaml': '# LEGACY',
    '.yml': '# LEGACY',
    '.toml': '# LEGACY',
    '.ts': '// LEGACY',
    '.tsx': '// LEGACY',
    '.js': '// LEGACY',
    '.rs': '// LEGACY',
    '.c': '// LEGACY',
    '.h': '// LEGACY',
    '.go': '// LEGACY',
    '.md': '<!-- LEGACY -->',
    '.json': '// LEGACY',
}

def should_scan(path):
    """Check if file should be scanned."""
    if any(skip in str(path) for skip in SKIP_DIRS):
        return False
    return path.suffix in EXTENSIONS

def has_legacy_keyword(content):
    """Check if content contains 'legacy' (case-insensitive)."""
    return 'legacy' in content.lower()

def has_legacy_caps(content):
    """Check if content contains 'LEGACY' in all caps."""
    return 'LEGACY' in content

def fix_violation(filepath):
    """Add LEGACY comment to file."""
    ext = filepath.suffix
    comment = COMMENT_STYLES.get(ext, '# LEGACY')
    
    content = filepath.read_text()
    
    # Add comment at the top (after shebang if present)
    lines = content.split('\n')
    insert_idx = 0
    
    if lines and lines[0].startswith('#!'):
        insert_idx = 1
    elif lines and lines[0].startswith('"""') or lines[0].startswith("'''"):
        # Skip docstring
        for i, line in enumerate(lines[1:], 1):
            if '"""' in line or "'''" in line:
                insert_idx = i + 1
                break
    
    lines.insert(insert_idx, comment)
    filepath.write_text('\n'.join(lines))
    return True

def main():
    print("🔍 Legacy Caps Audit")
    print("=" * 50)
    
    violations = []
    scanned = 0
    
    for root, dirs, files in os.walk(REPO_ROOT):
        # Skip directories
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS]
        
        for filename in files:
            filepath = Path(root) / filename
            if not should_scan(filepath):
                continue
            
            scanned += 1
            try:
                content = filepath.read_text()
            except:
                continue
            
            if has_legacy_keyword(content) and not has_legacy_caps(content):
                violations.append(filepath)
    
    print(f"  Scanned: {scanned} files")
    print(f"  Violations: {len(violations)}")
    print()
    
    if violations:
        print("Violations found:")
        for v in violations:
            print(f"  ❌ {v.relative_to(REPO_ROOT)}")
        
        print("\n🔧 Fixing violations...")
        for v in violations:
            fix_violation(v)
            print(f"  ✅ Fixed: {v.relative_to(REPO_ROOT)}")
        
        # Re-scan to verify
        print("\n🔍 Re-scanning...")
        remaining = 0
        for root, dirs, files in os.walk(REPO_ROOT):
            dirs[:] = [d for d in dirs if d not in SKIP_DIRS]
            for filename in files:
                filepath = Path(root) / filename
                if not should_scan(filepath):
                    continue
                try:
                    content = filepath.read_text()
                except:
                    continue
                if has_legacy_keyword(content) and not has_legacy_caps(content):
                    remaining += 1
        
        if remaining == 0:
            print("  ✅ All violations fixed!")
        else:
            print(f"  ⚠️ {remaining} violations remain")
    else:
        print("  ✅ No violations found!")
    
    return len(violations) == 0

if __name__ == "__main__":
    success = main()
    sys.exit(0 if success else 1)
