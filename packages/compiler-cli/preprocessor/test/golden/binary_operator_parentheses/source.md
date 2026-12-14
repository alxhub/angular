# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["parens.component.ts"]
}
```

# /parens.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-parens',
  template: `
    <span [title]="a || b ? c : d"></span>
    <span [title]="a && b ? c : d"></span>
    <span [title]="a ? b ?? c : d"></span>
    <span [title]="a ? b : c ?? d"></span>
    <span [title]="a ? b : c || d && e"></span>
    <span [title]="a === b ? c : d"></span>
    <span [title]="a || b && c || d"></span>
    <span [title]="a && b && c || d"></span>
    <span [title]="a % b * c"></span>
    <span [title]="a * b % c"></span>
    <span [title]="a * b / c"></span>
    <span [title]="a / b * c"></span>
    <span [title]="a + b % c"></span>
    <span [title]="a - (b - c)"></span>
    <span [title]="a == b == c"></span>
    <span [title]="a ** b ** c"></span>
    <span [title]="(a ** b) ** c"></span>
    <span [title]="f(a ?? b && c)"></span>
    <span [title]="!(a ?? b)"></span>
    <span [title]="(a ?? b).c"></span>
    <span [title]="[a ?? b || c]"></span>
    <span [title]="a ?? b ? c ?? d : e ?? f"></span>
    <span [title]="(a ? b : c) ?? d"></span>
    <span [title]="(a ? b : c) || d"></span>
    <span [title]="a < b && c > d"></span>
    <span [title]="a in b && c"></span>
    <span [title]="b ?? typeof a"></span>
    <span [title]="a % b % c"></span>
    <span [title]="a && (b || c)"></span>
  `,
  standalone: true,
})
export class ParensComponent {
  a: any; b: any; c: any; d: any; e: any; f: any;
}
```
