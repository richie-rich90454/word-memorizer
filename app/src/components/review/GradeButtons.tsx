import {useLocalization} from '../../hooks/useLocalization';
import type {Grade} from '../../api/types';
interface GradeButtonsProps{
    onGrade: (grade: Grade) => void;
    disabled?: boolean;
}
const GRADES: Grade[]=['forgot', 'hard', 'good', 'easy', 'perfect'];
interface GradeMeta{
    key: string;
    className: string;
}
const GRADE_META: Record<Grade, GradeMeta>={
    forgot: {key: 'review.grade.forgot', className: 'border-red-500 text-red-600 hover:bg-red-500 hover:text-white'},
    hard: {key: 'review.grade.hard', className: 'border-orange-500 text-orange-600 hover:bg-orange-500 hover:text-white'},
    good: {key: 'review.grade.good', className: 'border-yellow-500 text-yellow-700 hover:bg-yellow-500 hover:text-white'},
    easy: {key: 'review.grade.easy', className: 'border-green-500 text-green-600 hover:bg-green-500 hover:text-white'},
    perfect: {key: 'review.grade.perfect', className: 'border-primary text-primary hover:bg-primary hover:text-white'},
};
export function GradeButtons({onGrade, disabled}: GradeButtonsProps){
    const {t}=useLocalization();
    return (
        <div className="grid grid-cols-2 gap-2 sm:grid-cols-5" role="group" aria-label={t('review.grade.label')}>
            {GRADES.map((grade) => {
                const meta=GRADE_META[grade];
                return (
                    <button
                        key={grade}
                        type="button"
                        disabled={disabled}
                        onClick={() => onGrade(grade)}
                        className={`rounded border-2 bg-surface px-3 py-2 text-sm font-medium transition disabled:cursor-not-allowed disabled:opacity-50 ${meta.className}`}
                    >
                        {t(meta.key)}
                    </button>
                );
            })}
        </div>
    );
}
