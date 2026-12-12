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
    "parameter_unverified_type.ts"
  ],
  "angularCompilerOptions": {}
}
```

# /parameter_unverified_type.ts
```ts
import {Injectable, Optional} from '@angular/core';
import {SomeService} from './external';

export class LocalService {}

@Injectable()
export class ParameterizedInjectable {
  constructor(
    local: LocalService,
    external: SomeService,
    @Optional() optionalExternal: SomeService,
  ) {}
}
```

# /test_cmp_template.html
```html
<span>Test template</span>
```
