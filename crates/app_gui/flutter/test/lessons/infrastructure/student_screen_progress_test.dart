import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/lessons/use_cases/ports/assess_student_progress_use_case.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';

import '../student_page.dart';

void main() {
  group('when there is no progress to show', () {
    testWidgets('explains that the student has no instrument yet', (
      tester,
    ) async {
      await pumpStudent(tester, progress: const NoInstrumentAssigned());

      expect(
        find.text(
          'Instrumento ainda não definido para este aluno no SAM. '
          'O progresso não pode ser calculado.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('explains that an unrecognised level has no progress, showing '
        'what SAM wrote', (tester) async {
      await pumpStudent(tester, progress: const UnknownLevel('EXÓTICO'));

      expect(find.text('nível não reconhecido'), findsOneWidget);
      expect(find.text('Valor: EXÓTICO'), findsOneWidget);
      expect(
        find.text('O progresso não pode ser calculado para este nível.'),
        findsOneWidget,
      );
    });

    testWidgets('omits the unrecognised level when SAM wrote none', (
      tester,
    ) async {
      await pumpStudent(tester, progress: UnknownLevel(''));

      expect(find.text('nível não reconhecido'), findsOneWidget);
      expect(find.textContaining('Valor:'), findsNothing);
    });

    testWidgets('explains that progress is only for musicians', (tester) async {
      await pumpStudent(tester, progress: const NotAMusician());

      expect(
        find.text(
          'O progresso só é calculado para músicos; '
          'este aluno tem outra função no SAM.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('explains why progress is unavailable, with the details', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: AssessStudentProgressFailed(
          ErrorReport(
            reason: ErrorReason.sessionExpired,
            details: 'Session expired',
          ),
        ),
      );

      expect(
        find.text(
          'Progresso indisponível. Sua sessão expirou. Entre novamente.',
        ),
        findsOneWidget,
      );
      expect(find.text('Detalhes técnicos'), findsOneWidget);
    });

    testWidgets('explains why progress is unavailable in English', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: AssessStudentProgressFailed(
          ErrorReport(
            reason: ErrorReason.sessionExpired,
            details: 'Session expired',
          ),
        ),
        locale: const Locale('en'),
      );

      expect(
        find.text(
          'Progress unavailable. '
          'Your session has expired. Please sign in again.',
        ),
        findsOneWidget,
      );
    });
  });

  group('the progress of a student', () {
    testWidgets('lists every level of the journey by name', (tester) async {
      await pumpStudent(
        tester,
        progress: assessed(
          checkpoints: [
            for (final level in [
              Level.candidate,
              Level.practice,
              Level.youthService,
              Level.officialService,
              Level.officialized,
            ])
              checkpoint(level, CheckpointStatus.pending),
          ],
        ),
      );

      expect(find.text('Progresso'), findsOneWidget);
      expect(find.text('Candidato(a)'), findsOneWidget);
      expect(find.text('Ensaio'), findsOneWidget);
      expect(find.text('Reunião de Jovens e Menores'), findsOneWidget);
      expect(find.text('Culto Oficial'), findsOneWidget);
      expect(find.text('Oficialização'), findsOneWidget);
    });

    testWidgets('marks achieved, ready and pending checkpoints differently', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: assessed(
          checkpoints: [
            checkpoint(Level.practice, CheckpointStatus.achieved),
            checkpoint(Level.officialService, CheckpointStatus.readyForExam),
            checkpoint(Level.officialized, CheckpointStatus.pending),
          ],
          nextLevel: Level.officialService,
        ),
      );

      expect(achievedMark, findsOneWidget);
      expect(readyForExamMark, findsOneWidget);
      expect(pendingMark, findsOneWidget);
    });

    testWidgets('fills the path only as far as the last achieved level', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: assessed(
          checkpoints: [
            checkpoint(Level.practice, CheckpointStatus.achieved),
            checkpoint(Level.officialService, CheckpointStatus.achieved),
            checkpoint(Level.officialized, CheckpointStatus.pending),
          ],
          nextLevel: Level.officialized,
        ),
      );

      final colors = Theme.of(tester.element(achievedMark.first)).colorScheme;
      expect(pathColoured(colors.primary), findsOneWidget);
      expect(pathColoured(colors.surfaceContainerHighest), findsOneWidget);
    });

    testWidgets('says which checkpoints are ready for the exam in a tooltip', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: assessed(
          checkpoints: [
            checkpoint(Level.practice, CheckpointStatus.achieved),
            checkpoint(Level.officialService, CheckpointStatus.readyForExam),
          ],
          nextLevel: Level.officialService,
        ),
      );

      expect(
        find.byTooltip('Culto Oficial - pronto para a prova'),
        findsOneWidget,
      );
      expect(find.byTooltip('Ensaio'), findsOneWidget);
    });

    testWidgets('shows progress towards the next level while there is one', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: assessed(
          checkpoints: [
            checkpoint(Level.youthService, CheckpointStatus.achieved),
          ],
          msaRelativePercent: 40,
          methodRelativePercent: 75,
          nextLevel: Level.officialService,
        ),
      );

      expect(find.text('Rumo a: Culto Oficial'), findsOneWidget);
      expect(find.text('40%'), findsOneWidget);
      expect(find.text('75%'), findsOneWidget);
      expect(find.text('MSA'), findsOneWidget);
      expect(find.text('Método'), findsOneWidget);
      expect(find.text('Todos os níveis alcançados'), findsNothing);
    });

    testWidgets('names the levels in English', (tester) async {
      await pumpStudent(
        tester,
        progress: assessed(
          checkpoints: [
            checkpoint(Level.youthService, CheckpointStatus.readyForExam),
          ],
          nextLevel: Level.officialService,
        ),
        locale: const Locale('en'),
      );

      expect(find.text('Progress'), findsOneWidget);
      expect(find.text('Youth Meeting'), findsOneWidget);
      expect(
        find.byTooltip('Youth Meeting - ready for the exam'),
        findsOneWidget,
      );
      expect(find.text('Next: Official Service'), findsOneWidget);
    });

    testWidgets('celebrates once every level has been reached', (tester) async {
      await pumpStudent(
        tester,
        progress: assessed(
          checkpoints: [
            checkpoint(Level.officialized, CheckpointStatus.achieved),
          ],
        ),
      );

      expect(find.text('Todos os níveis alcançados'), findsOneWidget);
      expect(celebrationMark, findsOneWidget);
      expect(find.text('MSA'), findsNothing);
      expect(find.text('Método'), findsNothing);
    });
  });
}

ProgressAssessed assessed({
  required List<Checkpoint> checkpoints,
  double msaRelativePercent = 0,
  double methodRelativePercent = 0,
  Level? nextLevel,
}) => ProgressAssessed(
  ProgressAssessment(
    checkpoints: checkpoints,
    msaRelativePercent: msaRelativePercent,
    methodRelativePercent: methodRelativePercent,
    combinedPercent: 0,
    overallCheckpointPercent: 0,
    nextLevel: nextLevel,
  ),
);

Checkpoint checkpoint(Level level, CheckpointStatus status) =>
    Checkpoint(level: level, status: status, msaMet: true, methodMet: true);

Finder get achievedMark => find.byIcon(Icons.check_circle);

Finder get readyForExamMark => find.byIcon(Icons.star);

Finder get pendingMark => find.byIcon(Icons.radio_button_unchecked);

Finder get celebrationMark => find.byIcon(Icons.emoji_events);

Finder pathColoured(Color color) => find.byWidgetPredicate(
  (widget) => widget is Container && widget.color == color,
);
