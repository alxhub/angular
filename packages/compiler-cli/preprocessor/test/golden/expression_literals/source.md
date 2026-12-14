# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["literals.component.ts"]
}
```

# /literals.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-literals',
  template: `
    <span [title]="1e400"></span>
    <span [title]="-1e400"></span>
    <span [title]="1e21"></span>
    <span [title]="1.5e-7"></span>
    <span [title]="0.000001"></span>
    <span [title]="123456789012345680000"></span>
    <span [title]="0.1 + 0.2"></span>
    <span [title]="'\\u2028x'"></span>
    <span [title]="'\\u00e9\\u0041'"></span>
    <span [title]="'a\\fb\\vc'"></span>
    <span [title]="'\\0'"></span>
    <span [title]="'\\q\\'\\&quot;'"></span>
    <span [title]="'tab\\tnl\\nend'"></span>
    <span [title]="\`a\\\\b \\\${y} \\\`q\\\` \${x}\`"></span>
    <span [title]="\`\\u0041\\n\\0\`"></span>
    <span [title]="tag\`x\\\\y\${x}\`"></span>
  `,
  standalone: true,
})
export class LiteralsComponent {
  x = 1;
  y = 2;
  tag = (s: TemplateStringsArray, ...v: unknown[]) => s.raw.join('');
}
```
