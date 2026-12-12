# /tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true,
    "experimentalDecorators": true
  },
  "files": ["decorated.ts"]
}
```

# /decorated.ts

```ts
import {Component, Directive, Input, Pipe} from '@angular/core';

const CONFIG = makeConfig();
declare function makeConfig(): {selector: string};

// NG1002: @Directive takes at most one argument.
@Directive({selector: '[a]'}, {} as any)
export class TooManyArgs {}

// NG1001: the decorator argument must be an object literal.
@Component(CONFIG as any)
export class NotLiteral {}

// NG1003: the decorator must be called.
@Pipe
export class NotCalled {}

// NG1006: two Angular class decorators on the same class.
@Directive({selector: '[b]'})
@Component({selector: 'b', template: ''})
export class Collision {}

@Directive({selector: '[c]'})
export class StaticInput {
  // NG1100: member decorators are not allowed on static members.
  @Input() static value = '';
}
```
