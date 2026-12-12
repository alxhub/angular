# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["keys.component.ts"]
}
```

# /keys.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-keys',
  template: `
    <div [title]="{true: a, false: b, null: c, undefined: d}"></div>
    <div [title]="{in: a, instanceof: b, typeof: c, void: d, this: a}"></div>
    <div [title]="{'quoted-key': a, plain: b, a}"></div>
    <button (click)="handle({true: a, of: b})"></button>
  `,
  standalone: true,
})
export class KeysComponent {
  a = 1;
  b = 2;
  c = 3;
  d = 4;
  handle(value: unknown) {}
}
```
