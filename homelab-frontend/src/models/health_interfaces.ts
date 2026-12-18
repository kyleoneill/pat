export const bodyParts = [
  'Chest',
  'UpperBack',
  'LowerBack',
  'Shoulders',
  'Biceps',
  'Triceps',
  'Abs',
  'Legs',
  'Thighs',
  'Hamstrings',
  'Calves',
  'Glutes'
] as const

export type BodyPart = (typeof bodyParts)[number]

export interface ExerciseInput {
  slug: string
  name: string
  body_part: BodyPart
}

export interface Exercise extends ExerciseInput {
  _id: string
  user_id: string
}

export interface ExerciseAmount {
  exercise_id: string
  sets: number
  reps: number
}

export interface ExerciseGroupInput {
  slug: string
  name: string
  exercises: ExerciseAmount[]
}

export interface ExerciseGroup extends ExerciseGroupInput {
  _id: string
  user_id: string
}

export interface WorkoutInput {
  exercises: ExerciseAmount[]
  workout_length?: number | null
}

export interface Workout extends WorkoutInput {
  _id: string
  user_id: string
  date_time: number
}
