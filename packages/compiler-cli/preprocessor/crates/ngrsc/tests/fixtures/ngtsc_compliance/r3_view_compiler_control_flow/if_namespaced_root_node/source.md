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
    "if_namespaced_root_node.ts"
  ],
  "angularCompilerOptions": {}
}
```

# /if_namespaced_root_node.ts
```ts
import {Component} from '@angular/core';

@Component({
  template: `
    @if (expr) {
      <svg foo="1"></svg>
    } @else {
      <math foo="2"></math>
    }
  `,
})
export class MyApp {
  expr = true;
}
```
