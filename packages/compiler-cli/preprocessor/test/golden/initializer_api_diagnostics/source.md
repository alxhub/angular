# /tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["dir.ts"]
}
```

# /dir.ts

```ts
import {Directive, Input, input, model, output} from '@angular/core';

// NG8110: an initializer API called outside of a directive member initializer.
const stray = input('x');

@Directive({
  selector: '[dir]',
  // NG1051: `collides` is declared both here and through `input()`.
  inputs: ['collides'],
})
export class Dir {
  ok = input(0);
  collides = input('');
  // NG1050: an initializer API combined with a member decorator.
  @Input() decorated = input('');
  // NG1053: initializer APIs cannot be private.
  private hidden = input('');
  required = input.required<string>();
  // NG8118: a required input has no value yet while fields are initialized.
  early = this.required();
  changed = output<string>();
  value = model(0);
}
```
