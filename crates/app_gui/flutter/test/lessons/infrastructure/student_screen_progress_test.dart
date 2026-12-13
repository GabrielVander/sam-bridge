import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/lessons/use_cases/ports/assess_student_progress_use_case.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';

import '../../support/lessons.dart';

void main() {
  group('StudentScreen progress', () {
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

    testWidgets('explains that a level it does not recognise has no progress', (
      tester,
    ) async {
      await pumpStudent(tester, progress: UnknownLevel('EXÓTICO'));

      expect(find.text('nível não reconhecido'), findsOneWidget);
      expect(
        find.text('O progresso não pode ser calculado para este nível.'),
        findsOneWidget,
      );
    });

    testWidgets('shows the level SAM wrote when it is not recognised', (
      tester,
    ) async {
      await pumpStudent(tester, progress: UnknownLevel('EXÓTICO'));

      expect(find.text('Valor: EXÓTICO'), findsOneWidget);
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

  group('StudentScreen checkpoints', () {
    testWidgets('lists every checkpoint of the journey by label', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: ProgressAssessed(
          progressAssessment(
            checkpoints: [
              achievedCheckpoint(Level.youthService),
              readyForExamCheckpoint(Level.officialService),
              pendingCheckpoint(Level.officialized),
            ],
            nextLevel: Level.officialService,
          ),
        ),
      );

      expect(find.text('Progresso'), findsOneWidget);
      expect(find.text('Reunião de Jovens e Menores'), findsOneWidget);
      expect(find.text('Culto Oficial'), findsOneWidget);
      expect(find.text('Oficialização'), findsOneWidget);
    });

    const levelNames = {
      Level.candidate: 'Candidato(a)',
      Level.practice: 'Ensaio',
      Level.youthService: 'Reunião de Jovens e Menores',
      Level.officialService: 'Culto Oficial',
      Level.officialized: 'Oficialização',
    };

    for (final MapEntry(key: level, value: name) in levelNames.entries) {
      testWidgets('names the ${level.name} level', (tester) async {
        await pumpStudent(
          tester,
          progress: ProgressAssessed(
            progressAssessment(checkpoints: [pendingCheckpoint(level)]),
          ),
        );

        expect(find.text(name), findsOneWidget);
      });
    }

    testWidgets('marks achieved, ready and pending checkpoints differently', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: ProgressAssessed(
          progressAssessment(
            checkpoints: [
              achievedCheckpoint(Level.practice),
              readyForExamCheckpoint(Level.officialService),
              pendingCheckpoint(Level.officialized),
            ],
            nextLevel: Level.officialService,
          ),
        ),
      );

      expect(find.byIcon(Icons.check_circle), findsOneWidget);
      expect(find.byIcon(Icons.star), findsOneWidget);
      expect(find.byIcon(Icons.radio_button_unchecked), findsOneWidget);
    });

    testWidgets('says which checkpoints are ready for the exam in a tooltip', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: ProgressAssessed(
          progressAssessment(
            checkpoints: [
              achievedCheckpoint(Level.practice),
              readyForExamCheckpoint(Level.officialService),
            ],
            nextLevel: Level.officialService,
          ),
        ),
      );

      expect(
        find.byTooltip('Culto Oficial - pronto para a prova'),
        findsOneWidget,
      );
      expect(find.byTooltip('Ensaio'), findsOneWidget);
    });

    testWidgets('joins consecutive checkpoints with a connector that is filled '
        'only once the later one is achieved', (tester) async {
      await pumpStudent(
        tester,
        progress: ProgressAssessed(
          progressAssessment(
            checkpoints: [
              achievedCheckpoint(Level.practice),
              achievedCheckpoint(Level.officialService),
              pendingCheckpoint(Level.officialized),
            ],
            nextLevel: Level.officialized,
          ),
        ),
      );

      final scheme = Theme.of(tester.element(find.text('Progresso')))
          .colorScheme;

      expect(_connectorsColoured(scheme.primary), findsOneWidget);
      expect(
        _connectorsColoured(scheme.surfaceContainerHighest),
        findsOneWidget,
      );
    });

    testWidgets('shows progress towards the next level while there is one', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: ProgressAssessed(
          progressAssessment(
            checkpoints: [achievedCheckpoint(Level.youthService)],
            msaRelativePercent: 40,
            methodRelativePercent: 75,
            nextLevel: Level.officialService,
          ),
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
        progress: ProgressAssessed(
          progressAssessment(
            checkpoints: [readyForExamCheckpoint(Level.youthService)],
            nextLevel: Level.officialService,
          ),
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
        progress: ProgressAssessed(
          progressAssessment(
            checkpoints: [achievedCheckpoint(Level.officialized)],
          ),
        ),
      );

      expect(find.text('Todos os níveis alcançados'), findsOneWidget);
      expect(find.byIcon(Icons.emoji_events), findsOneWidget);
      expect(find.text('MSA'), findsNothing);
      expect(find.text('Método'), findsNothing);
    });
  });
}

Finder _connectorsColoured(Color color) => find.byWidgetPredicate(
  (widget) =>
      widget is Container &&
      widget.color == color &&
      widget.constraints?.maxHeight == 2,
);
