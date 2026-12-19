# Original delivery notes (anonymized)

These are the delivery notes of the original group submission, with the group
members' names and student numbers removed.

The work was divided among the four group members as follows: grid-search set-up;
visualizations; representation, fitness function and statistical analysis; and
selection, crossover and mutation methods.

The files `easy_first_grid_search.zip`, `easy_parameter_tuning.zip`,
`hard_first_grid_search.zip` and `hard_parameter_tuning.zip` have to be UNZIPPED
FIRST.

- `charles.py` includes the implementation of the Individual and Population classes.
  The Population class includes the `store` method that enables saving the results
  from grid-search executions in .csv files.
- `selection.py` contains the implementation of the selection methods adapted to
  this problem.
- `mutation.py` contains the implementation of the mutation methods adapted to this
  problem.
- `crossover.py` contains the implementation of the crossover methods adapted to
  this problem.
- `scheduling_problem.py` is the file where the best algorithm is implemented, based
  on the findings in `Statistical Analysis.ipynb`. It can run both difficulty
  versions of the problem: to switch between difficulty levels, uncomment one of
  the import lines and comment the other.
- `data_easy.py` provides the relevant data for the easy difficulty version
  (private hospital setting).
- `data_medium_hard.py` provides the relevant data for the medium-hard difficulty
  version (public hospital setting).
- `grid_search_combinations.py` searches for the best combination of crossover,
  mutation and selection methods. Each combination was executed 35 times with 100
  generations each. The fitness value of each generation of each run is stored in a
  .csv file in the `easy_first_grid_search` and `hard_first_grid_search` folders
  (depending on the difficulty level), inside the corresponding zip. The name of
  each file is a combination of the names of each method being used (crossover,
  mutation and selection, respectively).
- `grid_search_parameter_tuning.py` searches for the best values for mutation and
  crossover probabilities for the best model found in the previous file, combined
  with the two best mutation methods (`binary_mutation` and `swap_mutation`). Each
  combination was executed 35 times with 100 generations each, with results stored
  in the `easy_parameter_tuning` and `hard_parameter_tuning` folders (inside the
  corresponding zip).
- `Statistical Analysis.ipynb` is the Jupyter notebook where the statistical
  analysis of the stored fitness values was performed to select the best algorithm.
