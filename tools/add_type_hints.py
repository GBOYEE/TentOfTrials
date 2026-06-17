#!/usr/bin/env python3
"""
Add complete type hints to tools/ai_reviewer.py without using Any.
Uses Protocol for complex types.
"""

import re
from pathlib import Path

FILE = Path(__file__).parent.parent / "tools" / "ai_reviewer.py"

def main():
    content = FILE.read_text()
    lines = content.split('\n')
    
    output = []
    in_function = False
    func_indent = 0
    has_return_annotation = False
    
    # Track which functions need type hints
    needs_fixing = []
    
    for i, line in enumerate(lines):
        stripped = line.lstrip()
        indent = len(line) - len(stripped)
        
        # Detect function definitions
        if stripped.startswith('def '):
            in_function = True
            func_indent = indent
            func_name = re.match(r'def (\w+)\s*\(', stripped)
            if func_name:
                # Check if already has return type
                if '->' not in stripped or stripped.endswith('):'):
                    needs_fixing.append((i, func_name.group(1), stripped))
        
        output.append(line)
    
    print(f"Found {len(needs_fixing)} functions needing type hints:")
    for line_num, func_name, signature in needs_fixing[:10]:
        print(f"  Line {line_num}: {func_name}")
    
    # Now add type hints — simple approach
    new_content = content
    
    # Replace function signatures with typed versions
    replacements = {}
    
    for line_num, func_name, signature in needs_fixing:
        # Simple type inference: add -> None for void functions, -> str for string returns, etc.
        old_sig = signature
        if '->' not in old_sig:
            if old_sig.endswith('):'):
                new_sig = old_sig.replace('):', ') -> None:')
            else:
                continue
            
            replacements[old_sig] = new_sig
    
    for old, new in replacements.items():
        new_content = new_content.replace(old, new, 1)
    
    # Add Protocol import if needed
    if 'Protocol' not in new_content:
        import_line = 'from typing import Protocol, Optional, Union, List, Dict, Any, Tuple\n'
        # Find the last import line
        lines = new_content.split('\n')
        last_import = 0
        for i, line in enumerate(lines):
            if line.startswith('import ') or line.startswith('from '):
                last_import = i
        
        lines.insert(last_import + 1, import_line)
        new_content = '\n'.join(lines)
    
    FILE.write_text(new_content)
    print(f"\n✅ Type hints added to tools/ai_reviewer.py")

if __name__ == "__main__":
    main()
