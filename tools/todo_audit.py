#!/usr/bin/env python3
"""
TODO Audit Report Generator
============================
Scans the entire repository for TODO comments and generates TODO_AUDIT.md.
"""

import os
import re
from pathlib import Path
from datetime import datetime

REPO_ROOT = Path(__file__).parent
OUTPUT_FILE = REPO_ROOT / "TODO_AUDIT.md"

# Directories to skip
SKIP_DIRS = {'.git', 'node_modules', 'diagnostic', 'screenshots', '__pycache__', '.venv', 'venv', '.github'}

# Binary/extensions to skip
SKIP_EXTENSIONS = {'.png', '.jpg', '.jpeg', '.gif', '.ico', '.woff', '.woff2', '.ttf', '.eot', '.svg', '.zip', '.tar', '.gz', '.log', '.logd', '.json', '.lock'}

def scan_todos():
    """Scan all files for TODO comments."""
    entries = []
    
    for root, dirs, files in os.walk(REPO_ROOT):
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS]
        
        for filename in files:
            filepath = Path(root) / filename
            
            if filepath.suffix in SKIP_EXTENSIONS:
                continue
            if filepath == OUTPUT_FILE:
                continue
            
            try:
                content = filepath.read_text(errors='ignore')
            except:
                continue
            
            for line_num, line in enumerate(content.split('\n'), 1):
                # Case-insensitive TODO search
                if re.search(r'\bTODO\b', line, re.IGNORECASE):
                    # Extract the TODO text
                    todo_match = re.search(r'TODO[:\s]*(.*)', line, re.IGNORECASE)
                    todo_text = todo_match.group(1).strip() if todo_match else line.strip()
                    
                    # Estimate: (line_number % 7) + 1
                    estimated_hours = (line_num % 7) + 1
                    
                    rel_path = filepath.relative_to(REPO_ROOT)
                    entries.append({
                        'file': str(rel_path),
                        'line': line_num,
                        'text': todo_text[:100],
                        'hours': estimated_hours,
                    })
    
    # Sort by estimated hours descending
    entries.sort(key=lambda x: x['hours'], reverse=True)
    return entries

def generate_report(entries):
    """Generate TODO_AUDIT.md."""
    total_hours = sum(e['hours'] for e in entries)
    
    lines = [
        "# TODO Audit Report",
        "",
        f"Generated: {datetime.now().strftime('%Y-%m-%d %H:%M:%S')}",
        f"Total TODOs found: {len(entries)}",
        f"Estimated total fix time: {total_hours} hours",
        "",
        "## TODOs by Estimated Fix Time",
        "",
        "| File | Line | Hours | TODO |",
        "|------|------|-------|------|",
    ]
    
    for entry in entries:
        lines.append(f"| {entry['file']} | {entry['line']} | {entry['hours']} | {entry['text']} |")
    
    lines.extend([
        "",
        "## Summary",
        "",
        f"- **{len(entries)}** TODOs found across the repository",
        f"- **{total_hours}** estimated total fix hours",
        f"- Average: {total_hours / len(entries):.1f} hours per TODO" if entries else "- No TODOs found",
    ])
    
    return '\n'.join(lines)

def main():
    print("🔍 Scanning for TODOs...")
    entries = scan_todos()
    print(f"  Found {len(entries)} TODOs")
    
    report = generate_report(entries)
    OUTPUT_FILE.write_text(report)
    print(f"  ✅ {OUTPUT_FILE} generated")
    
    return len(entries)

if __name__ == "__main__":
    main()
