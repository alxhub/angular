# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["variadic.ts"]
}
```

# /variadic.ts
```ts
import { Component, Pipe } from '@angular/core';

@Pipe({ name: 'p' })
export class P {
  transform(...args: any[]) {
    return args;
  }
}

// A variadic pipe (more than 4 args) nested inside a literal: pure_literal_structures and
// pipe_variadic run in upstream order so the pipe args become a pure function.
@Component({
  selector: 'variadic-cmp',
  imports: [P],
  template: `
    <div [title]="{ x: y | p: 1 : 2 : 3 : 4 }"></div>
    <div [title]="[y | p: y : 2 : 3 : 4 : 5]"></div>
  `,
})
export class VariadicCmp {
  y = 1;
}
```
