# /tsconfig.json
```json
{
  "compilerOptions": {
    "target": "es2022",
    "module": "esnext",
    "experimentalDecorators": true,
    "emitDecoratorMetadata": false,
    "moduleResolution": "node"
  },
  "files": [
    "defer_extends_clause.ts",
    "defer_extends_clause_deps.ts"
  ],
  "angularCompilerOptions": {}
}
```

# /defer_extends_clause.ts
```ts
import {Component} from '@angular/core';
import {DeferDep, BaseCmp} from './defer_extends_clause_deps';

@Component({
  template: `
    @defer {
      <defer-dep/>
    }
  `,
  imports: [DeferDep],
})
export class MyApp extends BaseCmp {}
```

# /defer_extends_clause_deps.ts
```ts
import {Directive} from '@angular/core';

@Directive({selector: 'defer-dep'})
export class DeferDep {}

export class BaseCmp {}
```
