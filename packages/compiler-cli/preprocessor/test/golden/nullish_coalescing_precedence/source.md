# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["precedence.component.ts"]
}
```

# /precedence.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-precedence',
  template: `
    <span [title]="a ?? b && c"></span>
    <span [title]="a && b ?? c"></span>
    <span [title]="a || b ?? c"></span>
    <span [title]="a ?? b || c"></span>
    <span [title]="(a ?? b) || c"></span>
    <span [title]="a ?? (b || c)"></span>
    <span [title]="a ?? b ?? c"></span>
    <span [title]="a ?? b === c"></span>
    <span [title]="a === b ?? c"></span>
    <span [title]="a ?? b ? c : d"></span>
    <span [title]="!a ?? b"></span>
    <span [title]="a ?? b + c"></span>
    <span [title]="a && b || c && d"></span>
    <span [title]="a || b && c"></span>
    <span [title]="(a || b) && c"></span>
    <button (click)="x = a ?? b && c"></button>
  `,
  standalone: true,
})
export class PrecedenceComponent {
  a: any = null;
  b: any = 1;
  c: any = 2;
  d: any = 3;
  x: any;
}
```
