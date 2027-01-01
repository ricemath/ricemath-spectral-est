I will resolve the retained Python number-form type-check findings.
I will preserve the current dispatch rules and generated bindings.
I will run focused checks and tests, with the full gate reserved for merge tests.
The strict type check reproduced all four retained errors. I added a field-list annotation, split the variance constructor variable, and replaced nested dispatch lambdas with a typed function and partial application.
